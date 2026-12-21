"""Compare the complete pre- and post-fix parallel-fiber case grids."""
import csv
from itertools import product
from pathlib import Path

def read(name):
    with Path(__file__).with_name(name + ".tsv").open() as file:
        return list(csv.DictReader(file, delimiter="\t"))

seeds = ["1", "17", "123", "832"]
for old in (True, False):
    trajectories = read("prior" if old else "parallel")
    transfers = read("prior-exchange" if old else "exchange")
    assert len(trajectories) == 48 and len(transfers) == 80
    assert {(r["case"], r["model"], r["seed"]) for r in trajectories} == set(product(
        ("y", "z", "diagonal", "close"), ("model", "988.19", "release"), seeds))
    assert {(r["seed"], r["split"], r["path"]) for r in transfers} == set(product(
        seeds, ("1", "2", "7", "9", "32"), ("reload", "cpp", "back", "original")))
    for r in trajectories:
        bad = old and r["model"] == "release" and r["seed"] in ("1", "17")
        assert r["outcome"] == ("different" if bad else "same")
        assert (r["xyz"] == r["count"] == r["rng"] == "0") == (not bad)
        assert int(r["steps"]) == (64 if r["model"] == "release" else 20)
    for r in transfers:
        assert r["model"] == "fiber-parallel" and r["version"] == "4"
        assert r["end"] == "64" and r["status"] == "0" and r["axes"] == "24"
    passed = [r for r in transfers if r["xyz"] == r["rng"] == "1" and 0 <= float(r["max_nm"]) <= 1e-8]
    assert len(passed) == (64 if old else 80)
    print("prior" if old else "fixed", sum(r["outcome"]=="same" for r in trajectories),
          "trajectories,", len(passed), "transfers, max passing error", max(float(r["max_nm"]) for r in passed))
