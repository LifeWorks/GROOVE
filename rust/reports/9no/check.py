"""Verify that exchanging one motion decision exchanged both full histories."""
import csv
from pathlib import Path

ROOT = Path(__file__).resolve().parent


def rows(path):
    with path.open() as f:
        return {r["seed"]: r for r in csv.DictReader(f, delimiter="\t")}


def main():
    changes = rows(ROOT.parent/"9nl/modes.tsv")
    results = rows(ROOT/"motion.tsv")
    selected = [s for s, v in changes.items() if v["first"] != "0"]
    assert list(results) == selected and len(results) == 65
    for seed, r in results.items():
        orig = changes[seed]
        assert r["ordinary"] == orig["default"] == r["disabled"]
        assert r["compatibility"] == orig["compatibility"] == r["enabled"]
        assert orig["first"] == r["first"]
        assert r["first_compatibility_retry"] == r["first_enabled_retry"]
        assert 1 <= int(r["first_enabled_retry"]) < int(r["first"])
        assert r["enabled_xyz"] == r["disabled_xyz"] == "1"*11
        assert r["enabled_rng"] == r["disabled_rng"] == "1"*10
    print("first_difference\tstarts\txyz_both_ways\trng_both_ways")
    for t in range(2, 11):
        n = sum(r["first"] == str(t) for r in results.values())
        print(t, n, 22*n, 20*n, sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main()
