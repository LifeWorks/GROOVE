"""Verify all three solvers and both input forms at every distributed cut."""
import csv
from itertools import product
from pathlib import Path
import re

here = Path(__file__).resolve().parent


def table(name):
    with (here/name).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    for style, name in product(("compact","full"), ("additions.tsv","cuts.tsv")):
        file = Path(style)/name
        for stage in ("review","replay"):
            assert (here/file).read_bytes() == (here/stage/file).read_bytes()
    assert (here/"compact/additions.tsv").read_bytes() == (here/"full/additions.tsv").read_bytes()
    cases = ["-".join(key) for key in product(("box","sphere"), "UP", ("held","free"))]
    runs = table("replay/compact/additions.tsv")
    prefixes = {(r["case"],r["run"]): int(r["prefix"]) for r in runs}
    assert len(prefixes) == len(runs) == 128
    a,b = [table(f"replay/{style}/cuts.tsv") for style in ("compact","full")]
    assert len(a) == len(b) == len({(r["case"],r["run"],r["step"]) for r in a}) == 448
    for x,y in zip(a,b):
        assert {k for k in x if x[k] != y[k]} <= {"writer","history"}
        assert (x["writer"] != y["writer"]) == (prefixes[x["case"],x["run"]] >= 2)
        assert re.fullmatch("[0-9a-f]{64}", x["components"])
    print("case","segments","cuts","direct","first_add","late","cross","linked_migrations",sep="\t")
    for case in cases:
        group = [r for r in runs if r["case"] == case]
        saved = [r for r in a if r["case"] == case]
        assert len(group) == 16 and len(saved) == 56
        lookup = {(r["run"],r["step"]): r for r in saved}
        trace = {r["run"]:r["trace"] for r in group}
        for run in group:
            start, end = int(run["start"]), int(run["end"])
            for t in range(min(start+1,end),end+1):
                x = lookup[run["run"],str(t)]
                assert x["population"] == run["population"] and x["ranks"] == run["ranks"]
                if run["reference"] != "-":
                    y = lookup[run["reference"],str(t)]
                    assert all(x[k] == y[k] for k in x if k not in ("run","ranks"))
        assert trace["direct"] == trace["hybrid"] == trace["staged"]
        assert trace["partial"] == trace["advanced"]
        assert trace["final"] == trace["final_many"] and trace["final"].endswith(trace["tail"])
        sums = [sum(int(r[k]) for r in group) for k in ("cross","migrated_linked")]
        print(case,len(group),len(saved),trace["direct"],trace["partial"],trace["final"],*sums,sep="\t")
