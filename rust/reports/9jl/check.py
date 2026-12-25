"""Compare soluble turnover controls by case and keep exact original outcomes."""
import csv
from itertools import product
from pathlib import Path

here = Path(__file__).resolve().parent
keys = set(product("012", ("birth","empty","replace","state"), ("1","17","123","832")))


def read(path):
    with path.open() as stream:
        rows = list(csv.DictReader(stream, delimiter="\t"))
    selected = {(item["target"],item["mode"],item["seed"]):item for item in rows}
    assert selected.keys() == keys and len(rows) == len(keys)
    return selected


def summary(name):
    before = read(here.parent/"9jj"/(name+".tsv"))
    after = read(here/(name+".tsv"))
    changed = {k for k in after if after[k] != before[k]}
    if name == "sphere":
        assert changed == {("0","birth","17"),("1","birth","17")}
    else:
        assert changed == {("1","state","1")}
        assert before["1","state","1"]["bonds"] == "1" and after["1","state","1"]["bonds"] == "0"
    controls = [r for r in after.values() if r["cpp"] != "na"]
    assert len(controls) == (12 if name == "sphere" else 48)
    assert all(r["cpp"] == "0" and r["header"] == "1" for r in controls)
    assert all(r["native2"] == r["native6"] == "1" for r in after.values())
    fresh = sum(r["counts_diff"] == r["rng_diff"] == "-" and r["xyz"] == "1" for r in controls)
    imported = sum(r["from_cpp"+t] == "1" for r in controls for t in "26")
    returned = sum(r["to_cpp"+t] == "1" for r in controls for t in "26")
    assert (fresh, imported, returned) == ((12,24,24) if name == "sphere" else (20,24,49))
    print(name,len(changed),len(controls),fresh,2*len(after),2*len(controls),imported,returned,sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    print("geometry\tchanged\tcontrols\tfresh\tnative\tcuts\timported\treturned")
    for name in ("box","diagnostic","sphere"):
        summary(name)
