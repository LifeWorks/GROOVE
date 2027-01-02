"""Compare saved values to original tables and to independent fixed-case arithmetic."""
import csv
from decimal import Decimal as D, getcontext
import json
import os
from pathlib import Path
import sys

getcontext().prec = 60
U = D(2) ** -53
REF = Path(os.environ["ref"])
NAMES = ["A(c)", "A(q)", "A(c!1).A(q!1)"]
GROUPS = ["low", "baseline", "high"]
TIMES = ["0", "3e-07", "6e-07", "9e-07", "1.2e-06"]


def read_csv(f):
    with f.open(encoding="utf-8", newline="") as stream:
        return list(csv.DictReader(stream))


def close_fixed(actual, exact, units):
    # Predetermined, fixture-specific bounds in MULTI_COLUMN_REVIEW_PLAN.md.
    if exact is None or exact == 0:
        assert actual == exact, (actual, exact)
    else:
        assert abs(D(actual) - exact) <= D(units) * U, (actual, exact, units)


def verify(reports, study):
    independent = {g: read_csv(REF / f"{g}.csv") for g in GROUPS}
    moments = {(r["condition"], int(r["row"]), r["column"]): r for r in read_csv(REF / "groups.csv")}
    data = {(r["task"], int(r["row"])): r for r in read_csv(REF / "measurements.csv")}
    assert len(moments) == len(data) == 45
    assert [r["column"] for r in reports] == NAMES
    counts = points = slopes = 0
    for k, report in enumerate(reports):
        name = NAMES[k]
        bond = k == 2
        assert report["id"] == "4143365cf4542701" and report["complete"] is True
        assert report["rows"] == [1, 2, 3, 4, 5] and report["times_s"] == TIMES
        assert report["baseline"] == "baseline" and [g["name"] for g in report["groups"]] == GROUPS
        for i, g in enumerate(report["groups"]):
            assert g["n"] == g["completed"] == g["planned"] == len(g["observations"]) == 3
            assert g["excluded"] == [] and len(g["points"]) == 5
            for j, observation in enumerate(g["observations"]):
                task = f"c{i+1:03}-r{j+1:03}"
                assert observation["task"] == task and observation["seed"] == 123+i*3+j
                raw = read_csv(study / f"tasks/{task}/attempt-1/{j+1}/DATA/copy_numbers_time.dat")
                for row, (value, source, stamp) in enumerate(zip(observation["counts"], raw, TIMES, strict=True), 1):
                    m = data[task, row]
                    assert m["time_s"] == stamp == source["Time (s)"]
                    assert m["condition"] == g["name"] and int(m["seed"]) == observation["seed"]
                    expected = int(m[["free_c_sites", "free_q_sites", "cq_bonds"][k]])
                    assert type(value) is int and value == expected == int(source[name])
                    counts += 1
            for row, p in enumerate(g["points"], 1):
                orig = moments[g["name"], row, name]
                reference = independent[g["name"]][(row-1)*3+k]
                assert orig["time_s"] == reference["time_s"] == TIMES[row-1]
                assert reference["column"] == name and orig["n"] == reference["n"] == "3"
                for field, saved in [("mean", "mean"), ("sd", "sample_sd"), ("sem", "sem")]:
                    assert float(p[field]).hex() == float(orig[saved]).hex() == float(reference[saved]).hex()
                changed = i == 0 and row in (2, 4)
                delta = D(1 if bond else -1) / 3 if changed else D(0)
                base = 0 if bond else 3
                close_fixed(p["mean"], base+delta, 6)
                close_fixed(p["sd"], 1/D(3).sqrt() if changed else 0, 6)
                close_fixed(p["sem"], D(1)/3 if changed else 0, 6)
                close_fixed(p["difference"], delta, 7)
                close_fixed(p["percent"], None if bond else 100*delta/3, 250)
                points += 1
        slope = report["local_slope"]
        assert slope["unavailable"] is None and slope["unit"] == "copies / (s^-1)"
        assert len(slope["values"]) == 5
        for row, value in enumerate(slope["values"], 1):
            exact = D(-1 if bond else 1)/3000000000 if row in (2, 4) else 0
            close_fixed(value, exact, D(8)/1000000000)
            slopes += 1
    assert (counts, points, slopes) == (135, 45, 15)
    print("PASS 135/135 integers vs both raw sources, 45/45 moments bit-exact, 15/15 slopes, nulls and independent formulas")


if __name__ == "__main__":
    for tag in sys.argv[1:]:
        print(tag)
        verify([json.loads(Path(f"{tag}-{k}.json").read_bytes()) for k in range(3)], Path("study"))
