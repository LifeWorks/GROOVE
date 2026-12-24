"""Compare every full segment, immediate save and rank change."""
import csv
import re
from pathlib import Path

here = Path(__file__).parent


def read(file):
    with (here/file).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


if not __debug__:
    raise SystemExit("enable assertions")
assert [(r["job"], r["state"], r["exit"]) for r in read("receipts.tsv")] == [
    (str(j), "F", "0") for j in [335421, 335422, 335423, 335425, 335426, 335427]]
assert (here/"control.tsv").read_bytes() == (here.parent/"9ii/assemblies.tsv").read_bytes()
assert (here/"replay.tsv").read_bytes() == (here.parent/"9ip/assemblies.tsv").read_bytes()
rows = read("rigid_rates.tsv")
assert len(rows) == 90
fields = "poses actions counts histogram observables cif transitions".split()
for name in ("trimer", "mobile", "replay", "shared", "stateful", "sphere"):
    group = {r["run"]: r for r in rows if r["case"] == name}
    assert len(group) == 15
    ids = {}
    for row in group.values():
        assert ids.setdefault(row["edits"], row["writer"]) == row["writer"]
        assert all(re.fullmatch("[0-9a-f]{64}", row[k]) for k in fields)
        if row["start"] == row["end"]:
            assert all(int(row[k]) == 0 for k in "regions associations cross releases migrated migrated_linked replays".split())
        else:
            assert row["writer"] == row["history"]
    assert len(set(ids.values())) == len(ids) == 4
    for a, b in [("one", "four"), ("held", "held_many"), ("direct", "staged"),
                 ("active", "advanced"), ("final", "final_many")]:
        assert all(group[a][k] == group[b][k] for k in fields + ["writer", "history", "associations", "releases"])
    for label in ("now", "restore"):
        target = group[label]["writer"] if name in ("stateful", "sphere") else ids["-"]
        assert group[label]["history"] == target
    if name not in ("trimer", "shared"):
        assert int(group["held"]["max_bonds"]) == 1 and group["held"]["releases"] == "0"
        assert int(group["active"]["releases"]) > 0
    assert group["tail"]["cif"] == group["final"]["cif"]
    assert group["pause"]["writer"] == group["pause"]["history"]
    assert group["final"]["associations"] == group["final"]["releases"] == "0"
print("90 rate segments, 24 immediate saves, 30 matched pairs and 40 unchanged controls")
