"""Reconstruct live sets, bond changes and signed counts from the saved frames."""
import argparse
import csv
from collections import Counter
from itertools import product
from pathlib import Path

HERE = Path(__file__).resolve().parent
MODES = {
    "contact": "forward reverse mirror arrows bond blocked many separate shared",
    "release": "cycle mixed shared",
    "birth": "free bound cycle mixed shared",
}


def records(root, mode, name, field):
    table = {}
    with (root/f"{mode}_{name}.tsv").open() as f:
        for row in csv.DictReader(f, delimiter="\t"):
            key = row["case"], int(row["seed"]), int(row["cut"]), row[field] if field == "tag" else int(row[field])
            assert key not in table
            table[key] = row
    return table


def ints(s):
    return [] if s == "-" else list(map(int, s.split(",")))


def recount(mode, case, live, cursor, pairs, high, copies, labels):
    if mode == "birth":
        assert sum(copies[5:]) == pairs
        assert 4 == copies[0] + copies[5] == copies[2] + copies[5]
        assert high == copies[1]+2*copies[6]+copies[7]
        if case == "shared":
            assert labels == [live-9+pairs]
            return [live-9]
        assert labels == [cursor-5, pairs, 4-(cursor-live)]
        return [labels[0], labels[2]]
    if mode == "release":
        assert high == copies[1]+copies[4] and sum(copies[3:]) == pairs
        if case == "shared":
            return [labels[0]-pairs]
        assert labels[1] == pairs
        return [labels[0]]
    assert high == copies[2 if case == "mirror" else 1]+pairs
    if case in ("bond", "blocked"):
        assert labels == [high, pairs]
        return [high]
    initial = 1 if case in ("reverse", "mirror") else 2 if live == 8 else 0
    net = high-initial
    if case in ("arrows", "separate"):
        assert net == labels[1]-labels[0]
    elif case == "shared":
        assert labels[0] >= abs(net) and (labels[0]-net) % 2 == 0
    else:
        assert [net] == labels
    return labels


def summary(mode, case, runs, steps, saved, dormant):
    totals = Counter()
    for seed, k in product((1, 17, 123), (1, 3, 6)):
        cut = (k+10)//2
        hashes = {}
        for tag, n, threads, first, last in [
                ("one", 1, 1, k, 10), ("origin", 4, 1, k, k),
                ("four", 4, 1, k, 10), ("hybrid", 2, 2, k, 10),
                ("pause", 4, 1, k, cut), ("tail", 2, 2, cut, 10)]:
            r = runs.pop((case, seed, k, tag))
            assert [int(r[c]) for c in ("ranks", "threads", "start", "end", "frames")] == [
                n, threads, first, last, last-first+1]
            assert int(r["manifests"]) == len({last} | {t for t in range(first+1, last+1) if t % 8 == 0})
            digests = tuple(r[c] for c in ("poses", "counts", "labels"))
            assert all(len(h) == 64 and int(h, 16) for h in digests)
            assert hashes.setdefault((first, last), digests) == digests
            totals.update(runs=1, frames=int(r["frames"]), saves=int(r["manifests"]))
        for t in range(k, 11):
            key = case, seed, k, t
            r = steps.pop(key)
            ids = set(ints(r["ids"]))
            links = set() if r["links"] == "-" else {tuple(map(int, p.split("-"))) for p in r["links"].split(",")}
            live, cursor, born, lost, size, joined, split, edits, high = (
                int(r[c]) for c in "live cursor born lost bonds joined split switches high".split())
            assert len(ids) == live and sorted(ids) == ints(r["ids"]) and ids <= set(range(cursor))
            assert len(links) == size and all(a < b for a, b in links)
            bound = {i for pair in links for i in pair}
            assert len(bound) == 2*size and bound <= ids
            copies, labels = ints(r["copies"]), ints(r["labels"])
            assert sum(copies) == live-size
            values = recount(mode, case, live, cursor, size, high, copies, labels)
            if t == k:
                old, previous, pairs = ids, cursor, links
                assert edits == 0
            elif mode == "release" or (mode == "contact" and case in ("arrows", "separate", "shared")):
                assert sum(values)-old_total == edits
            assert cursor >= previous and ids-old == set(range(previous, cursor))
            assert born == len(ids-old) and lost == len(old-ids)
            assert joined == len(links-pairs) and split == len(pairs-links)
            totals.update(rows=1, changes=edits, births=born, removals=lost, bonds=joined, breaks=split)
            old, previous, pairs, old_total = ids, cursor, links, sum(values)
            if t not in (k, cut, 8, 10):
                continue
            s = saved.pop(key)
            assert (live, cursor) == (int(s["live"]), int(s["cursor"]))
            assert ints(s["labels"]) == values
            seen, sourced = set(), 0
            for item in ([] if s["records"] == "-" else s["records"].split(",")):
                pair, d, w, state, channel = item.split(":")
                a, b = map(int, pair.split("-"))
                assert a < b and pair not in seen and a in ids-bound and b in ids
                if b in bound:
                    other, = (x+y-b for x, y in links if b in (x, y))
                    dormant.append((mode, case, seed, k, t, a, b, other, d, w, state, channel))
                    totals.update(dormant=1)
                assert float(d) > 0 and float(w) > 0 and int(state) in (0, 1)
                assert int(channel) in ((0, 1, 2) if mode == "contact" else (0,))
                sourced += int(channel != "0")
                seen.add(pair)
            assert (len(seen), sourced) == (int(s["histories"]), int(s["sourced"]))
            totals.update(histories=len(seen), sourced=sourced, at_cut=sourced if t == k else 0,
                          negative=int(min(values) < 0))
    return totals


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("root", type=Path, nargs="?", default=HERE)
    parser.add_argument("--allow-bound", action="store_true", help="audit pre-396 evidence")
    parser.add_argument("--list-bound", type=Path)
    args = parser.parse_args()
    dormant = []
    keys = "runs frames saves rows changes births removals bonds breaks histories sourced at_cut negative dormant".split()
    print("mode", "case", "cuts", *keys, sep="\t")
    for mode, cases in MODES.items():
        inputs = [records(args.root, mode, name, field) for name, field in [("runs", "tag"), ("states", "step"), ("saved", "step")]]
        for case in cases.split():
            totals = summary(mode, case, *inputs, dormant)
            print(mode, case, 9, *(totals[key] for key in keys), sep="\t")
        assert not any(inputs)
    if args.list_bound:
        with args.list_bound.open("w") as f:
            print(*"mode case seed cut step owner peer partner distance weight state channel".split(), sep="\t", file=f)
            for record in dormant:
                print(*record, sep="\t", file=f)
    if not args.allow_bound:
        assert not dormant, (len(dormant), dormant[:1])


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main()
