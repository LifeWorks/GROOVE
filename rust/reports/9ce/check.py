"""Check natural fallback and optionally compare a retained same-version PBS run."""
import csv
from itertools import product
from pathlib import Path
import sys

here = Path(__file__).resolve().parent
with (here/"crowded_plane.tsv").open() as f:
    rows = list(csv.DictReader(f, delimiter="\t"))
with (here/"before.tsv").open() as f:
    old = list(csv.DictReader(f, delimiter="\t"))
assert len(rows) == len(old) == 12
grid = list(product(("12","16","30"),("1.0","1.05","1.15","1.3")))
for key, r, a in zip(grid, rows, old):
    assert key == (r["points"],r["radius"]) == (a["points"],a["radius"])
    assert r["seed"] == a["seed"] == "123"
    assert r["result"] == "same" and r["native"] == "1"
    assert r["xyz"] == r["count"] == r["rng"] == "-"
    assert r["contacts"] == r["points"]
    assert (r["attempts"] == "100") == (int(r["fallback"]) > 0)
assert sum(int(r["fallback"]) > 0 for r in rows) == 9
assert sum(int(r["fallback"]) for r in rows) == 10
assert sum(a["result"] == "different" for a in old) == 6
print("12 traces match, 9 reach 100 draws, 10 fallback calls")
with (here/"regression.tsv").open() as f:
    runs = list(csv.DictReader(f, delimiter="\t"))
assert len({r["job"] for r in runs}) == len(runs) == 19
for r in runs:
    if r["table"] != "-":
        assert (here.parent/r["archive"]).is_file()
if len(sys.argv) == 2:
    for r in runs:
        folder = Path(sys.argv[1]) / (r["job"] + ".bcm11")
        log = (folder/"job.log").read_text()
        assert "Testing b8c56f16516ad1042ed42133063089e209c92ae9" in log
        assert log.splitlines()[-1] == "exit=0", folder
        if r["table"] == "-":
            assert sum(int(line.split()[3]) for line in log.splitlines()
                       if line.startswith("test result: ok.")) == 457
        else:
            assert (folder/r["table"]).read_bytes() == (here.parent/r["archive"]).read_bytes(), folder
    for job, name, archive in [(604,"contests","9cd/contests"), (605,"edits","9by/edits"),
                               (611,"events","9bu/events")]:
        assert (Path(sys.argv[1])/f"316{job}.bcm11/{name}.tsv").read_bytes() == (
                here.parent/(archive+".tsv")).read_bytes()
    print("19 jobs on one revision, 457 functional tests, 21 archived tables")
