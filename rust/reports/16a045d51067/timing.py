"""Aggregate rank-zero phase costs per run. No simulation required."""
import csv
import sys
from collections import defaultdict
from pathlib import Path
from statistics import median

columns = "region select masks motion migration frame".split()


def collect(source):
    with open("phases.tsv", "w") as out:
        print("run", "rank", *columns, sep="\t", file=out)
        for path in sorted(source.glob("*.times")):
            for line in path.read_text().splitlines():
                tag, *values = line.split()
                assert tag == "resident_profile" and len(values) == 7
                print(path.stem, *map(int, values), sep="\t", file=out)


def rows(name):
    with open(name) as src:
        yield from csv.DictReader(src, delimiter="\t")


def summarize():
    phases = defaultdict(dict)
    for r in rows("phases.tsv"):
        run, rank = r["run"], int(r["rank"])
        assert rank not in phases[run]
        values = [int(r[col]) for col in columns]
        assert min(values) >= 0 and sum(values[1:]) <= values[0]
        phases[run][rank] = values
    checksums = set()
    groups = defaultdict(dict)
    for row in rows("results.tsv"):
        checksums.add(row["sha256"])
        mode, rep, nodes, ranks, threads = (row[k] for k in
            ("version", "rep", "nodes", "ranks", "threads"))
        key = mode, nodes, ranks, threads
        assert rep not in groups[key]
        elapsed = float(row["seconds"])
        if mode == "serial":
            assert key == ("serial", "1", "1", "1")
            groups[key][rep] = [elapsed]
            continue
        run = "-".join([mode, rep, nodes, ranks, threads])
        parts = phases.pop(run)
        assert sorted(parts) == list(range(int(ranks)))
        region, *timed = [n / 1e9 for n in parts[0]]
        assert elapsed + 0.01 >= region
        groups[key][rep] = [elapsed, elapsed-region, region-sum(timed), *timed]
    assert not phases and len(checksums) == 1 and len(groups) == 9
    serial = median(v[0] for v in groups["serial", "1", "1", "1"].values())
    print("mode nodes ranks threads wall speedup outside_region unassigned select masks motion migration frame")
    for key, data in sorted(groups.items()):
        assert set(data) == {"1", "2", "3"}
        wall, *times = map(median, zip(*data.values()))
        print(*key, *(f"{x:.4f}" for x in [wall, serial/wall, *times]))


def controls():
    samples = defaultdict(dict)
    for row in rows("launch.tsv"):
        key = tuple(int(row[k]) for k in ("nodes", "ranks", "threads"))
        mode = row["command"]
        group = samples[key, mode]
        assert row["rep"] not in group
        group[row["rep"]] = float(row["seconds"])
    print("nodes ranks threads hostname help")
    for key in [(1, 4, 1), (2, 4, 1), (2, 4, 2), (2, 8, 1)]:
        values = []
        for mode in ("host", "help"):
            group = samples.pop((key, mode))
            assert set(group) == {"1", "2", "3"} and min(group.values()) > 0
            values.append(median(group.values()))
        print(*key, *values)
    assert not samples


if __name__ == "__main__":
    assert __debug__
    if len(sys.argv) > 1:
        collect(Path(sys.argv[1]))
    summarize()
    controls()
