"""Verify the appended-particle counter groups, schedules, and rank paths."""
from collections import defaultdict, Counter
from itertools import product
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "9sw"))
from check import data, jobs

FACES = ("sheet","catalyst","substrate")
LAYOUT = dict(immediate=(1,1,2,2), one=(1,4,1,1), cpp=(1,4,4,1),
              pause=(1,2,2,2), resume=(2,4,4,1), slow=(4,10,1,1),
              balanced=(4,10,4,1), hybrid=(4,10,2,2))
SOLVER = "22a1bed58ace805c205d9b6ddaf94f7d0d4adeb7"


def verify():
    jobs("9ti", "3a6de70add26d42f8e1d78b3db0e5f04a80efb2a", {
        "space":(0,69), "serial":(101,0), "functional":(101,0)})
    jobs("9tk", SOLVER, {"space":(0,69), "serial":(0,937), "functional":(0,816)})
    jobs("9tl", SOLVER, {face:(1,0) for face in FACES})
    jobs("9tm", SOLVER, {face:(0,0) for face in FACES})
    totals = Counter()
    for face in FACES:
        assert not data("9tl",face)
        rows = data("9tm",face)
        controls = defaultdict(dict)
        for row in rows:
            key = tuple(int(row[k]) for k in ("seed","free_first","shared"))
            part = row["segment"]
            assert row["face"] == face and part not in controls[key]
            assert tuple(int(row[k]) for k in ["start","end","ranks","workers"]) == LAYOUT[part]
            assert int(row["frames"]) == int(row["end"])-int(row["start"])+1
            assert all(len(row[k]) == 64 for k in ["counts","labels","poses","transitions","serial"])
            totals["segments"] += 1
            for k in ("reports","frames"):
                totals[k] += int(row[k])
            controls[key][part] = row
        assert controls.keys() == set(product(range(1,5),range(2),range(2)))
        for (seed, free, shared), parts in controls.items():
            assert parts.keys() == LAYOUT.keys()
            assert len({r["serial"] for r in parts.values()}) == 1
            for group in [("one","cpp"), ("slow","balanced","hybrid")]:
                for k in ("poses","labels","counts","transitions"):
                    assert len({parts[p][k] for p in group}) == 1
            for part, row in parts.items():
                other = controls[seed, free, 1-shared][part]
                assert all(row[k] == other[k] for k in ("poses","counts","transitions"))
    print(dict(totals))


if __name__ == "__main__":
    assert __debug__
    verify()
