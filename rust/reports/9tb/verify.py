"""Limit the #425 change to the two ambiguous, distant planar encounters."""
import math
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "9sw"))
from check import FIELDS, jobs, rows


def verify():
    jobs("9tb", "3eb95af9b825f15c6af4674770e32c93abd972ea", {
        "space": (0, 69), "serial": (0, 932), "functional": (0, 811),
        "sheet": (1, 0), "mixed": (1, 0),
    })
    for name, baseline in [("mixed", "9sw/exchange"), ("mixed_fresh", "9sw/fresh"),
                           ("sheet_fresh", "9sy/fresh")]:
        assert (HERE / (name + ".tsv")).read_bytes() == (HERE.parent / (baseline + ".tsv")).read_bytes()
    old = rows("9sy", "exchange")
    new = rows("9tb", "sheet")
    fresh = rows("9tb", "sheet_fresh")
    assert new.keys() == old.keys() == fresh.keys() and len(new) == 160
    changed = {k for k in new if new[k] != old[k]}
    assert changed == {("box-sheetbefore-3", 9), ("box-sheetafter-3", 9)}
    for key in sorted(changed):
        pose = fresh[key]
        distance = math.dist(*[[float(pose["cpp_" + k + a]) for a in "xyz"] for k in "AB"])
        assert distance > 7.35
        assert old[key]["reason"].endswith("ambiguous C++ contact history source")
        row = new[key]
        assert row["reason"] == "-" and len(row["final_sha256"]) == 64
        assert all(row[k] == "1" for k in ["own", "read", "cut", "native", "recut", "live", *FIELDS])
        print(*key, f"{distance:.8f} nm")
    accepted = [r for r in new.values() if r["read"] == "1"]
    assert len(accepted) == 141
    assert all(r["reason"].endswith("overlapping free pair") for r in new.values() if r["read"] == "0")
    assert sum(10-int(r["step"]) for r in accepted) == 614
    assert [sum(int(r[k]) for r in accepted) for k in FIELDS] == [585,377,579,614,377]
    print("141 planar imports, 19 original overlaps, unchanged mixed and fresh controls")


if __name__ == "__main__":
    assert __debug__
    verify()
