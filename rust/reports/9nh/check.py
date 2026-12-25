"""Recount the separate distributed paths and compare the saved digests."""
import csv
from itertools import product
from pathlib import Path

ROOT = Path(__file__).resolve().parent
PARTS = {
    "one": (0, 1), "four": (0, 1), "middle": (1, 1),
    "held": (1, 3), "held_many": (1, 3), "go": (1, 1),
    "full": (1, 10), "advanced": (1, 10), "tail": (5, 10),
    "fresh": (0, 10), "plain": (1, 10), "plain_many": (1, 10),
    "pair": (1, 2), "paused": (2, 2), "through": (2, 10), "through_many": (2, 10),
}
EQUAL = dict(four="one", held_many="held", advanced="full",
             plain_many="plain", through_many="through")
FIELDS = "domains changes counts histogram observables transitions complexes cif".split()


def rows(name):
    with (ROOT/name).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def identity(r):
    return r["second"], r["order"], r["label"]


def main():
    cases = list(product(("10", "10000"), ("forward", "reverse"), ("distinct", "shared", "silent")))
    print("rate\tsecond\torder\tstarts\tsegments\tframes\tfresh_R\theld_R\tfull_Q\tthrough_R")
    for rate in ("slow", "stop"):
        records, frames = rows(rate+".tsv"), rows(rate+"_events.tsv")
        assert [(identity(r), r["part"]) for r in records] == list(product(cases, PARTS))
        assert [(identity(r), r["part"], int(r["step"])) for r in frames] == [
            (c, p, t) for c in cases for p, (a, b) in PARTS.items() for t in range(a, b+1)]
        assert len(records) == 192 and len(frames) == 1080
        assert all(r["rate"] == rate and r["version"] == "44" for r in records+frames)
        stats = {}
        for case in cases:
            second, order, label = case
            digests = {}
            events = {p: {} for p in PARTS}
            for r in records:
                if identity(r) != case:
                    continue
                part = r["part"]
                assert (int(r["start"]), int(r["end"])) == PARTS[part]
                assert all(len(r[k]) == 64 for k in FIELDS)
                digests[part] = tuple(r[k] for k in FIELDS)
            for r in frames:
                if identity(r) != case:
                    continue
                t, state, p, q, last = (int(r[k]) for k in "step state pip2P visitQ visitR".split())
                assert int(t > 0) <= state <= min(3, t)
                assert p == (state if label == "shared" else int(state > 0))
                assert q == (label == "distinct" and state >= 2)
                assert last == (label == "distinct" and state == 3)
                history = events[r["part"]]
                assert 0 <= state-history.get(t-1, state) <= 1
                history[t] = state
            for many, single in EQUAL.items():
                assert events[many] == events[single] and digests[many] == digests[single]
            for split, base in (("one", "fresh"), ("middle", "one"), ("go", "one"),
                                ("plain", "fresh"), ("tail", "full"), ("pair", "full"),
                                ("paused", "pair")):
                assert all(s == events[base][t] for t, s in events[split].items())
            assert events["through"][2] == events["paused"][2]
            if rate == "stop":
                assert set(events["held"].values()) == {1}
            stats[case] = (events["fresh"][10] == 3, events["held"][3] == 3,
                           events["full"][10] == 2, events["through"][10] == 3)
        for second, order in product(("10", "10000"), ("forward", "reverse")):
            sample = [v for c, v in stats.items() if c[:2] == (second, order)]
            assert len(set(sample)) == 1
            print(rate, second, order, 3, 48, 270, *map(sum, zip(*sample)), sep="\t")
        for order in ("forward", "reverse"):
            assert any(any((v[0], v[1], v[3])) for c, v in stats.items() if c[1] == order)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main()
