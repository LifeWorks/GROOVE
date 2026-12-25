"""Check all rate cuts, including the ten fast controls with no binding."""
from collections import Counter
import csv
from pathlib import Path

root = Path(__file__).resolve().parent


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def main():
    records = read(root/"review/release.tsv")
    track = read(root/"review/release_events.tsv")
    baseline = {}
    for speed, name in (("1", "medium"), ("25", "fast")):
        for row in read(root.parent/f"9nr/review/{name}.tsv"):
            baseline[speed, row["order"], row["target"], row["seed"]] = row
    initial = read(root/"release.tsv")
    assert len(records) == len({tuple(r.values())[:4] for r in records}) == 28
    assert len(initial) == 10 and len(track) == 204
    for old, row in zip(initial, records):
        assert all(old.get(k, v) == v for k, v in row.items())
        assert old["back3"] == row["before"] and old["back4"] == row["after"]
    totals = {}
    offset = 0
    for r in records:
        key = tuple(r.values())[:4]
        speed, order, target, seed = key
        assert baseline[key]["centers"] == r["centers"]
        begin = int(r["begin"])
        bound = int(baseline[key]["bound"])
        assert (speed, seed, begin, bound) in (("1", "123", 2, 9), ("25", "123", 2, 0),
                                                ("25", "832", 8, 3))
        totals.setdefault((speed, seed), Counter())
        values = totals[speed, seed]
        values["starts"] += 1
        values["releases"] += int(bool(bound))
        for t in range(begin, 11):
            e = track[offset]
            offset += 1
            assert tuple(e.values())[:5] == tuple(r.values())[:5] and int(e["step"]) == t
            held = int(bound > 0 and t < begin+2)
            assert list(map(int, tuple(e.values())[6:])) == [0, 1-held, 0, held, 0, held, 1]
            values["frames"] += 1
        assert r["final"] == r["original"] == r["continuation"] == r["before"] == "ok"
        assert r["after"] == ("terminal" if seed == "832" else "ok")
        for p, name in (("n", "native"), ("s", "serial")):
            for part in ("held", "u", "moved", "freeze", "open", "cut"):
                assert r[p+part] == "ok"
                values[name] += 1
        values["imports"] += 1
        values["returns"] += 1+(r["after"] == "ok")
    assert offset == len(track)
    keys = "starts releases frames native serial imports returns".split()
    print("speed", "seed", *keys, sep="\t")
    for key, totals in totals.items():
        print(*key, *(totals[k] for k in keys), sep="\t")


if __name__ == "__main__":
    main()
