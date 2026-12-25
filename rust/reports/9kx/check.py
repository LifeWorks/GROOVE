"""Summarize parent imports, native and serial cuts, and both C++ returns."""
from collections import Counter
import csv
import gzip
from itertools import product
from pathlib import Path
import re

here = Path(__file__).resolve().parent


def table(path):
    with (here/path).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def compare(name, modes, seeds):
    compact, full = [here/name/f"{style}.tsv" for style in ("compact", "full")]
    assert compact.read_bytes() == full.read_bytes()
    rows = table(compact)
    grid = list(product(("box", "sphere"), modes, ("0", "1", "2"), "UP", seeds))
    assert [tuple(r[k] for k in ("shape","mode","order","gate","seed")) for r in rows] == grid
    groups = {}
    for r in rows:
        case = (r["shape"], r["mode"])
        trace = r["trace"]
        assert len(trace) == 10 and not (set(trace) - set("BCDEP."))
        assert ("E" if r["gate"] == "U" else "D") not in trace
        assert all(re.fullmatch("[0-9a-f]{64}", r[k]) for k in ("counts", "labels", "xyz", "rng"))
        assert [r["native"], r["serial"]] == ["5", "4"]
        status = r["from_cpp"], r["initial"], r["later"]
        if case[1] == "free":
            assert status == ("exit-1", "exit--11", "exit--11")
        else:
            assert status == ("ok",)*3
        totals = groups.setdefault(case, Counter())
        totals.update(starts=1, bound=int(bool(set("DE") & set(trace))),
                      D_to_P=int("DP" in trace), E_to_P=int("EP" in trace),
                      old_to_P=int("BP" in trace or "CP" in trace),
                      native=int(r["native"]), serial=int(r["serial"]),
                      incoming=int(status[0]=="ok"), returned=status[1:].count("ok"))
    return groups


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    for job, passed in (("346429", 22), ("346453",811), ("346456",701)):
        text = (here/(job+".log.txt")).read_text()
        assert text.rstrip().endswith("exit=0")
        assert sum(map(int,re.findall(r"^test result: ok\. (\d+) passed;", text, re.M))) == passed
    for style in ("compact", "full"):
        partial = table(f"bridge/{style}.tsv")
        assert len(partial) == 12
        for a,b in zip(partial,table(f"review/{style}.tsv")):
            assert a.pop("from_cpp") == "1" and b.pop("from_cpp") == "ok" and a == b
        for shape in ("box", "sphere"):
            with gzip.open(here/"review"/style/(shape+"-parent.log.txt.gz"), "rt") as f:
                log = f.read()
            assert "Rmaxlimit: 37.5804" in log and "Cannot fit complex 1 into simulation volume." in log
    summary = compare("review", ("held","free","wide"), ("123","17"))
    summary.update(compare("active", ("active",), ("123","17","7","83")))
    keys = "starts bound D_to_P E_to_P old_to_P native serial incoming returned".split()
    print("shape", "mode", *keys, sep="\t")
    for (shape,mode), row in sorted(summary.items()):
        print(shape, mode, *(row[k] for k in keys), sep="\t")
