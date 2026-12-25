"""Join all selected histories and separate the first different draw from a rejected pose."""
from collections import Counter
import csv
from pathlib import Path

ROOT = Path(__file__).resolve().parent


def rows(file):
    with file.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def main():
    subset = {int(r["seed"]): r for r in rows(ROOT.parent/"9nl/modes.tsv")}
    expected = set(range(58001, 58129)) | subset.keys()
    saved = rows(ROOT/"control.tsv")
    assert [int(r["seed"]) for r in saved] == sorted(expected)
    visits = {}
    for r in rows(ROOT/"visits.tsv"):
        key = int(r["seed"]), r["mode"], int(r["step"])
        assert key not in visits and r["visitor"] == "0"
        hit = float(r["draw"]) < float(r["threshold"])
        assert hit == (r["after"] != "-")
        visits[key] = r
    counts = Counter()
    for row in saved:
        seed = int(row["seed"])
        assert all(row[k] == "ok" for k in "native serial incoming return5 counts_row obs_row xyz_line".split())
        assert (row["same_rng"], row["duplicate"], row["original"]) == ("10", "1", row["path"])
        assert len(row["same_xyz"]) == 11 and len(row["same_rng_modes"]) == 10
        for mode, label in [("ordinary", "ordinary"), ("full", "path")]:
            current = 0
            for t, after in enumerate(row[label], 1):
                v = visits.get((seed, mode, t))
                if v is not None:
                    assert int(v["before"]) == current
                    if v["after"] != "-":
                        current = int(v["after"])
                assert current == int(after)
        if seed not in subset:
            assert row["ordinary"] == row["path"]
            counts["prefix_equal"] += 1
            continue
        pair = subset[seed]
        assert (pair["default"], pair["compatibility"]) == (row["ordinary"], row["path"])
        t = int(pair["first"])
        if not t:
            counts["rare_equal"] += 1
            continue
        old, new = (visits.get((seed, mode, t)) for mode in ("ordinary", "full"))
        assert pair["default"][:t-1] == pair["compatibility"][:t-1]
        assert pair["default"][t-1] != pair["compatibility"][t-1]
        if not old or not new:
            group = "one_visit"
        elif old["draw"] != new["draw"]:
            group = "different_draw"
        elif old["rejection"] != new["rejection"] and "-" not in (old["after"], new["after"]):
            group = "pose"
        else:
            group = "different_threshold"
        counts[group] += 1
    print("category\tseeds")
    for group, n in sorted(counts.items()):
        print(group, n, sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main()
