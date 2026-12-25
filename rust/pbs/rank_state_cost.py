"""Compare rank-local event decisions and traffic for both point solvers."""
import csv
from collections import Counter
from pathlib import Path
import sys

ROOT = Path(sys.argv[1])
REPORTS = Path("rust/reports")
COUNTS = "rounds flags messages bytes alltoall_calls allgather_calls idle_routes".split()
TIME = "communication_ns step_ns partition_ns pack_ns post_ns wait_ns unpack_ns".split()
IDENTITY = "mode case seed cut tag ranks threads steps rank_steps".split()


def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def source(stage, mode):
    entry, = (x for x in rows(REPORTS/stage/"queue.tsv") if x["test"] == mode)
    job = entry["job"]
    receipt, = (x for x in rows(REPORTS/stage/"receipts.tsv") if x["job"] == job)
    assert receipt["state"] == "F" and receipt["exit"] == "0"
    folder = ROOT.parent/(job + ".bcm11")
    variables = dict(p.split("=") for p in entry["variables"].split(","))
    log = (folder/"job.log").read_text().splitlines()
    assert log[:2] == ["Testing "+variables["REVISION"], "Driver "+variables["DRIVER"]]
    assert log[-1] == "exit=0" and variables["POINT_STATE"] == mode
    runs = REPORTS/stage/(mode+"_runs.tsv")
    assert runs.read_bytes() == (folder/"runs.tsv").read_bytes()
    print(stage, job, mode, *log[:3])
    return folder, rows(runs)


def inspect(folder, rank, start, stop):
    flow, profile = [rows(folder/f"{name}-{rank}.tsv") for name in ("traffic", "exchange")]
    events = (folder/f"events-{rank}.tsv").read_bytes()
    assert len(events.splitlines()) == stop-start+2
    assert len(flow) == len(profile) == stop-start
    steps = []
    for t, (traffic, exchange) in enumerate(zip(flow, profile), start+1):
        assert int(traffic["step"]) == int(exchange["step"]) == t
        row = {k: int(v) for k, v in {**traffic, **exchange}.items()}
        assert row["alltoall_calls"] == 2*row["rounds"]
        assert row["allgather_calls"] == 2*row["flags"]
        assert min(row.values()) >= 0
        steps.append(row)
    return events, steps


def compare(old, new, mode, run):
    key = [run[s] for s in ("case", "seed", "cut", "tag", "ranks", "threads")]
    case, seed, cut, tag, ranks, _ = key
    start, stop = map(int, (run["start"], run["end"]))
    name = f"{case}-{seed}-{cut}/{tag}"
    diff = int(mode == "contact")
    n = int(ranks)
    counters = (Counter(), Counter())
    for rank in range(n):
        (events, before), (other, after) = [inspect(root/name, rank, start, stop) for root in (old, new)]
        assert events == other, (name, rank)
        for a, b in zip(before, after):
            assert all(a[k] == b[k] for k in ("before", "after", "flags")), (name, rank, a, b)
            assert a["rounds"]-b["rounds"] == diff, (name, rank, a, b)
            if n == 1:
                assert not (a["bytes"] or b["bytes"] or a["messages"] or b["messages"])
            for count, sample in zip(counters, (a, b)):
                count.update(sample)
    return [mode, *key, stop-start, n*(stop-start)], counters


def main():
    with (ROOT/"counts.tsv").open("w") as f, (ROOT/"timing.tsv").open("w") as g:
        writers = [(csv.writer(stream, delimiter="\t", lineterminator="\n"), fields)
                   for stream, fields in ((f, COUNTS), (g, TIME))]
        for writer, fields in writers:
            writer.writerow(IDENTITY+[prefix+key for prefix in ("old_", "new_") for key in fields])
        for mode, expected in (("contact", 486), ("release", 162), ("birth", 270)):
            old, runs = source("9pr", mode)
            new, repeated = source("9pt", mode)
            assert runs == repeated and len(runs) == expected
            for run in runs:
                key, totals = compare(old, new, mode, run)
                for writer, fields in writers:
                    writer.writerow(key+[sample[k] for sample in totals for k in fields])
            print(mode, len(runs), "segments")


if __name__ == "__main__":
    main()
