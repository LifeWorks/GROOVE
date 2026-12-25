"""Check absolute frame ranges, migration totals and the independent-seed comparison."""
import csv
from itertools import product
from pathlib import Path

BASE = Path(__file__).resolve().parent


def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def main():
    modes = ("stock", "fast")
    parts = ("one", "hybrid", "native", "pause", "same", "fewer", "single", "alternate")
    records = rows(BASE/"regions.tsv")
    assert [(r["mode"], int(r["origin"]), r["part"]) for r in records] == list(
        product(modes, range(1, 12), parts))
    frames = rows(BASE/"frames.tsv")
    assert [(r["mode"], int(r["origin"]), int(r["step"])) for r in frames] == [
        (m, k, t) for m in modes for k in range(1, 12) for t in range(k, 12)]
    original = {(r["mode"], int(r["step"])): r for r in rows(BASE.parent/"9ou/direct.tsv")}
    print("mode\tsegments\tframes\towners_changed\tmanifest_returns\talternate_advanced\tone_rank_frames\tchanges")
    for m in modes:
        count = moved = resumed = advances = changes = 0
        for k in range(1, 12):
            cut = (11+k)//2
            common = [f for f in frames if f["mode"] == m and int(f["origin"]) == k]
            for t, frame in enumerate(common, k):
                assert int(frame["P"])+int(frame["U"]) == 108
                if t == k:
                    assert frame["changed"] == "0"
                    assert all(frame[name] == original[m, k][name] for name in "UP")
                else:
                    delta = int(frame["P"])-int(common[t-k-1]["P"])
                    n = int(frame["changed"])
                    assert abs(delta) <= n <= 108 and (n-delta) % 2 == 0
                    changes += n
            runs = {r["part"]: r for r in records if r["mode"] == m and int(r["origin"]) == k}
            for name, r in runs.items():
                resume = name in ("same", "fewer", "single")
                start, end = cut if resume else k, cut if name == "pause" else 11
                assert (int(r["start"]), int(r["end"])) == (start, end)
                assert int(r["frames"]) == end-start+1
                assert r["seed"] == ("-" if resume else "53" if name == "alternate" else "19")
                assert (int(r["ranks"]), int(r["threads"])) == {
                    "one": (1, 1), "hybrid": (2, 2), "native": (4, 1), "pause": (4, 1),
                    "same": (4, 1), "fewer": (2, 2), "single": (1, 1), "alternate": (2, 1)}[name]
                if end == start or r["ranks"] == "1":
                    assert r["migrated"] == "0"
                ref = runs["same" if resume else name if name in ("alternate", "pause") else "one"]
                assert all(r[key] == ref[key] for key in ("poses", "counts", "hist"))
                count += int(r["frames"])
                moved += int(r["migrated"])
                resumed += resume
            assert (runs["one"]["poses"] != runs["alternate"]["poses"]) == (k < 11)
            advances += k < 11
        print(m, 88, count, moved, resumed, advances, 66, changes, sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main()
