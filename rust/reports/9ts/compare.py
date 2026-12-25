"""Recompute all startup medians and compare the two rigid builds."""
from collections import defaultdict
import csv
from pathlib import Path
from statistics import median
import sys

root = Path(__file__).resolve().parent.parent


def read(folder, name):
    with (folder/(name+".tsv")).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def profile(folder):
    raw, spans = read(folder, "startup"), read(folder, "spans")
    assert (len(raw), len(spans)) == (252, 36)
    groups = defaultdict(lambda: defaultdict(dict))
    def key(r):
        return r["series"], r["ranks"], r["threads"], r["mode"]
    for r in raw:
        assert int(r["remaining_ns"]) + int(r["first_step_ns"]) == int(r["step_total_ns"])
        timers = ("entry_wait_ns", "open_ns", "initial_frame_ns", "ready_wait_ns", "step_total_ns")
        if r["mode"] == "base":
            assert all(r[k] == "-" for k in (*timers[:-1], "from_entry_ns"))
        else:
            assert int(r["from_entry_ns"]) == sum(int(r[k]) for k in timers)
        sample = groups[key(r)][int(r["repeat"])]
        rank = int(r["rank"])
        assert rank not in sample
        sample[rank] = r
    assert len(groups) == len(spans)
    results = {}
    for row in spans:
        k = key(row)
        trials = groups.pop(k)
        assert set(trials) == {1, 2, 3}
        assert all(set(by_rank) == set(range(int(row["ranks"]))) for by_rank in trials.values())
        for field, value in row.items():
            if field.endswith("_ns"):
                maxima = []
                for trial in trials.values():
                    column = [r[field] for r in trial.values()]
                    if value == "-":
                        assert set(column) == {"-"}
                    else:
                        maxima.append(max(map(int, column)))
                if maxima:
                    assert median(maxima) == int(value)
        results[k] = row
    return results


def stable(row):
    exempt = {"host", "speedup", "efficiency"}
    return {k: v for k, v in row.items() if k not in exempt and not k.endswith(("_ns", "_ms", "_pct"))}


def main():
    a, b = root/"9tp/rigid", root/"9ts/rigid"
    assert (root/"9tq/cuts.tsv").read_bytes() == (root/"9ts/cuts.tsv").read_bytes()
    for table, n in (("startup", 252), ("timings", 84), ("steps", 1680),
                     ("collectives", 420), ("summary", 12)):
        x, y = read(a, table), read(b, table)
        assert len(x) == len(y) == n
        for i, (old, new) in enumerate(zip(x, y)):
            assert stable(old) == stable(new), (table, i)
    profile(root/"9tp/reactive")
    first, last = profile(a), profile(b)
    assert first.keys() == last.keys()
    writer = csv.writer(sys.stdout, delimiter="\t", lineterminator="\n")
    writer.writerow("series ranks threads mode metric before_ns after_ns".split())
    for k, old in first.items():
        for field, value in old.items():
            if field.endswith("_ns") and value != "-":
                writer.writerow((*k, field, value, last[k][field]))


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main()
