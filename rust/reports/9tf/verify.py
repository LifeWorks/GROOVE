"""Reconcile the two edit stages and the original failed validation prefixes."""
from collections import Counter, defaultdict
from itertools import product
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "9sw"))
from check import data, jobs

MODES = dict(one=(1,4,1,1,0), other=(1,4,4,1,1), hybrid=(1,2,2,2,0),
             changed=(2,4,4,1,0), balanced=(4,10,4,1,1), pause=(4,6,2,2,0))
MODES.update({"return": (4,10,1,1,0), "continue": (6,10,4,1,0)})
FACES = ("catalyst", "substrate", "sheet")
REV = "d961a139e4138f7671f91d57e33e93c5c825f90e"


def verify():
    for stage, code in [("9te", 1), ("9tf", 0)]:
        jobs(stage, REV, {face: (code,0) for face in FACES})
    totals = Counter()
    for face in FACES:
        old = data("9te", face)
        rows = data("9tf", face)
        assert len(old) == 136 and rows[:136] == old
        assert len(rows) == 352
        groups = defaultdict(dict)
        for r in rows:
            key = r["case"], r["declaration"]
            mode = r["mode"]
            assert r["face"] == face and mode not in groups[key]
            assert tuple(int(r[f]) for f in ("start","end","ranks","threads","balanced")) == MODES[mode]
            assert int(r["frames"]) == int(r["end"]) + 1 - int(r["start"])
            assert all(r[f] == "0" for f in ("joins","releases","cross","migrated"))
            assert all(len(r[f]) == 64 for f in ("pose","counts","labels","transitions"))
            for f in ("frames","reports","switches"):
                totals[f] += int(r[f])
            groups[key][mode] = r
        expected = set()
        for kind, seed in product(("forward","reverse","mirror","before","after"),range(1,5)):
            case = f"box-{face}{kind}-{seed}"
            for name in (["original"] if kind in ("forward","mirror") else ["original","both","back"]):
                expected.add((case,name))
        assert groups.keys() == expected
        for (case, name), runs in groups.items():
            assert runs.keys() == MODES.keys()
            for a,b in (("one","other"),("return","balanced")):
                for key in ("pose","counts","labels","transitions","switches"):
                    assert runs[a][key] == runs[b][key]
            if name == "both":
                for mode, row in runs.items():
                    ref = groups[case, "original"][mode]
                    for key in ("pose","counts","transitions","switches"):
                        assert row[key] == ref[key]
    print(3*352, "segments", dict(totals))


if __name__ == "__main__":
    assert __debug__
    verify()
