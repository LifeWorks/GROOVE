"""Recount all bond changes, encounter sets and trajectory segments."""
import csv
from collections import Counter
from itertools import product
from pathlib import Path

HERE = Path(__file__).resolve().parent
CASES = ("history-3 dual-1 partial-3 partial-5 self-3 compete-1 spectator-3 reverse-2 "
         "sphere-random-3 sphere-ordinary-3 sphere-bound-3 sphere-cycle-3 sphere-edge-3 "
         "sphere-many-3 plane-1 plane-2 mixed-1 mixed-2 labeled-1").split()


def rows(name):
    with (HERE / (name + ".tsv")).open() as f:
        yield from csv.DictReader(f, delimiter="\t")


def index(name, key):
    table = {}
    for r in rows(name):
        k = r["case"], int(r["seed"]), key(r)
        assert k not in table
        table[k] = r
    return table


def check():
    segments = index("origins", lambda r: r["part"])
    bonds = index("bonds", lambda r: int(r["step"]))
    histories = {}
    for r in rows("contacts"):
        a, b = int(r["left"]), int(r["right"])
        k = r["case"], int(r["seed"]), int(r["step"])
        peers = histories.setdefault(k, {})
        assert a < b and (a, b) not in peers
        peers[a, b] = float(r["distance"]), float(r["weight"]), int(r["state"])
    saved = {}
    print("case\tseed\tsegments\tframes\tmoves\tcheckpoints\tlive\tinitial\tjoined\tsplit\tfinal\tcontacts")
    for name, seed in product(CASES, (19, 53)):
        k = int(name[-1])
        cut = (k+10)//2
        totals = Counter()
        digests = {}
        for part, ranks, threads, start, end in [
            ("one", 1, 1, k, 10), ("hybrid", 2, 2, k, 10), ("native", 4, 1, k, 10),
            ("origin", 4, 1, k, k), ("pause", 4, 1, k, cut),
            ("same", 4, 1, cut, 10), ("fewer", 2, 2, cut, 10)
        ]:
            r = segments.pop((name, seed, part))
            assert [int(r[key]) for key in ("ranks", "threads", "start", "end")] == [ranks, threads, start, end]
            assert int(r["frames"]) == end-start+1
            assert int(r["histories"]) == len(histories.get((name, seed, end), {}))
            assert 1 <= int(r["saves"]) <= max(1, end-start)
            if ranks == 1 or start == end:
                assert int(r["migrations"]) == 0
            hashes = tuple(r[field] for field in ("poses", "counts", "hist"))
            assert all(len(h) == 64 and int(h, 16) for h in hashes)
            assert hashes == digests.setdefault((start, end), hashes)
            totals.update({key: int(r[key]) for key in ("frames", "migrations", "saves")})
        for t in range(k, 11):
            key = name, seed, t
            r = bonds.pop(key)
            links = [] if r["links"] == "-" else [tuple(map(int, s.split("-"))) for s in r["links"].split(",")]
            current = set(links)
            occupied = {i for pair in links for i in pair}
            assert links == sorted(current) and len(current) == int(r["pairs"]) == len(occupied)//2
            assert all(0 <= a < b < int(r["live"]) for a, b in links)
            counts = r["counts"].split(",")
            dt = 1e-6 if name == "labeled-1" else 1e-7
            assert abs(float(counts[0])-t*dt) < 1e-15
            assert sum(map(int, counts[1:])) == int(r["live"])-len(current)
            peers = histories.pop(key, {})
            if r["histories"] == "-":
                assert not peers and t not in (k, cut, 10)
            else:
                assert int(r["histories"]) == len(peers)
            for (a, b), (d, w, state) in peers.items():
                assert 0 <= a < b < int(r["live"]) and d > 0 and w > 0
                assert a not in occupied and b not in occupied and state in (0, 1)
            if t == k:
                live, old, initial = int(r["live"]), current, len(current)
                source = live, current, counts, peers
                assert source == saved.setdefault(name, source)
                if name == "partial-5":
                    assert list(map(int, counts[1:])) == [0, 0, 0, 2, 2]
                if name == "history-3":
                    assert sorted(w for _, w, _ in peers.values()) == [0.9889822267275115, 1.0580635151101176]
            assert live == int(r["live"])
            assert (int(r["joined"]), int(r["split"])) == (len(current-old), len(old-current))
            totals.update(joined=len(current-old), split=len(old-current), contacts=len(peers))
            old = current
        assert initial + totals["joined"] - totals["split"] == len(current)
        print(name, seed, 7, totals["frames"], totals["migrations"], totals["saves"], live, initial,
              totals["joined"], totals["split"], len(current), totals["contacts"], sep="\t")
    assert not segments and not bonds and not histories


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    check()
