"""Recover class counts from global partner rows, including sparse owner cuts."""
from collections import Counter, defaultdict
import csv
from itertools import product

from point_classes_reference import groups, seeds, pairs, prepare
from rank_regions import ROOT, digest, invoke, merged, table

bins = ("3d", "mixed", "2d")


def model(group, seed):
    work = ROOT/f"{group}-{seed}"
    prepare(work, group, seed)
    text = (work/"parms.inp").read_text().replace("start parameters",
                                                "start parameters\n    assocDissocWrite = True")
    (work/"model.inp").write_text(text)
    points = ((-1, -20, 0), (1, -20, 0), (-20, -0.6, -48.4),
              (-20, 0.6, -50), (-1, 20, -50), (1, 20, -50))
    (work/"centers.txt").write_text("".join(
        f"ATOM  {i:5} COM    {letter} {i:5}    {x:8.3f}{y:8.3f}{z:8.3f}\n"
        for i, (letter, (x, y, z)) in enumerate(zip("ABCDEF", points), 1)))
    return work


def check(work, n, first, last, group):
    steps = range(first, last+1)
    def ranks(key):
        return merged(key, "--ranks", n, work)
    poses, events, log = map(ranks, ("domains", "dimer-events", "changes"))
    copies = merged("counts", *(work/f"DATA/copy_numbers_time_{i}.dat" for i in range(n)))
    totals = list(csv.DictReader(copies))
    assert len(totals) == len(steps)
    partners = {t: {} for t in steps}
    for row in csv.DictReader(poses, delimiter="\t"):
        t, i = int(row["step"]), int(row["id"])
        assert int(row["kind"]) == i and i not in partners[t]
        if i >= 3:
            assert float(row["z"]) == -50
        partners[t][i] = row["partner"]
    seen = defaultdict(list)
    for line in log:
        t, action, a, i, s, b, j, q = line.split(",")
        assert s == q == "0" and int(j) == int(i)+1 and a+b == pairs["bmp"[int(i)//2]]
        seen[int(t.removeprefix("ITR:"))].append((action, int(i)//2))
    assert set(seen).issubset(set(steps))
    report = list(csv.DictReader(events, delimiter="\t"))
    assert [int(row["step"]) for row in report] == list(steps)
    old, observations = set(), {}
    total = Counter()
    for t, row, counts in zip(steps, report, totals):
        p = partners[t]
        assert set(p) == set(range(6))
        bound = {i//2 for i, peer in p.items() if peer != "-"}
        assert all(p[i] == (str(i ^ 1) if i//2 in bound else "-") for i in range(6))
        assert len(bound) == int(row["dimers"])
        current = []
        for i, key in enumerate("bmp"):
            assert i not in bound or key in group
            a, b = pairs[key]
            assert int(counts[a+"(s)"]) == int(counts[b+"(s)"]) == int(i not in bound)
            if key in group:
                assert int(counts[f"{a}(s!1).{b}(s!1)"]) == int(i in bound)
            for prefix, action, changed in (("formed_", "BOND", bound-old),
                                            ("broken_", "BREAK", old-bound)):
                count = int(row[prefix+bins[i]])
                assert count == int(t != first and i in changed), (work, t, i, row)
                total[prefix+bins[i]] += count
                if count:
                    current.append((action, i))
        assert sorted(current) == sorted(seen[t])
        start = 1+6*(t-first)
        observations[t] = poses[start:start+6], counts, row
        old = bound
    ranks_data = [row for i in range(n) for row in table(work/f"events-{i}.tsv")]
    for name in ("cross", "migrated_dimers"):
        total[name] = sum(int(r[name]) for r in ranks_data)
    return observations, [digest(rows) for rows in (poses, copies, events, log)], total


def trial(group, seed, writer):
    folder = model(group, seed)
    start = ["-s", str(seed), "-c", "centers.txt"]
    origin = invoke(folder, "original", start + ["--export-cpp"], 1)
    native = ["--import-native", origin/"restart.rsdat", "-s", "19"]
    cpp = ["--import-cpp", origin/"restart.dat", "-s", "19"]
    def resume(label, at):
        return ["-r", f"{label}/restart-{at}/manifest"]
    baselines = {}
    for kind, label, first, end, n, nt, args, balance in (
            ("fresh", "one", 0, 10, 1, 1, start, False),
            ("fresh", "hybrid", 0, 10, 2, 2, start, False),
            ("fresh", "four", 0, 10, 4, 1, start, True),
            ("fresh", "begin", 0, 3, 4, 1, start, True),
            ("fresh", "middle", 3, 6, 2, 2, resume("begin", 3), True),
            ("fresh", "last", 6, 10, 1, 1, resume("middle", 6), False),
            ("import", "text", 1, 10, 1, 1, cpp, False),
            ("import", "binary", 1, 10, 4, 1, native, True),
            ("import", "pause", 1, 4, 2, 2, cpp, True),
            ("import", "tail", 4, 10, 4, 1, resume("pause", 4), False)):
        out = invoke(folder, label, args, end, n, nt, balance)
        rows, hashes, counters = check(out, n, first, end, group)
        reference = baselines.setdefault(kind, rows)
        for t, row in rows.items():
            assert row[:2] == reference[t][:2], (folder, label, t)
            if t != first:
                assert row[2] == reference[t][2], (folder, label, t)
        writer.writerow([group, seed, kind, label, first, end, n, nt,
                         *(counters[k] for k in columns), *hashes])
        print(group, seed, label, counters["cross"])


columns = [prefix+key for prefix in ("formed_", "broken_") for key in bins] + ["cross", "migrated_dimers"]


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    with (ROOT/"segments.tsv").open("w") as out:
        writer = csv.writer(out, delimiter="\t", lineterminator="\n")
        writer.writerow(["class", "seed", "origin", "segment", "first", "end", "ranks", "threads",
                         *columns, "poses_sha256", "counts_sha256", "events_sha256", "changes_sha256"])
        for group, seed in product(groups, seeds):
            trial(group, seed, writer)
            out.flush()
    results = table(ROOT/"segments.tsv")
    assert len(results) == 160
    for key in columns:
        if key != "migrated_dimers":
            assert sum(int(row[key]) for row in results) > 0, key
