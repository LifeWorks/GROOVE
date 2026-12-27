"""Verify archived cpu_compare receipts and reproduce their wall-time summaries."""

import csv
from pathlib import Path
import re
from statistics import median
import sys

REPORTS = Path(__file__).resolve().parents[1] / "reports"
WORK = {"planar": 2000, "sphere": 1000, "catalyst": 12000}


def read(path):
    with path.open() as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def check(folder, job):
    def output(suffix):
        return folder / f"{job}.{suffix}"

    request, = [r for r in read(folder / "queue.tsv") if r["job"] == job]
    receipt, = [r for r in read(folder / "receipts.tsv") if r["job"] == job]
    assert request["test"] == receipt["test"] == "cpu_compare"
    assert receipt["state"] == "F" and receipt["exit"] == "0"
    assert receipt["queue"] == request["queue"]
    opts = dict(v.split("=", 1) for v in request["variables"].split(","))
    log = output("log.txt").read_text()
    assert f'Before {opts["BASE_REV"]} After {opts["REVISION"]}\n' in log
    assert log.endswith("PASS optimizations preserve all pilot outputs\nexit=0\n")
    inputs = read(REPORTS / "9adz/376277.input-hashes.tsv")
    expected = [(r["group"], r["file"], r["sha256"]) for r in inputs if r["group"] in WORK]
    assert sorted(re.findall(r"^INPUT (\S+) (\S+) (\w+)$", log, re.M)) == sorted(expected)
    pilot = REPORTS / "9adr/376254.agreement.tsv"
    assert output("agreement.tsv").read_bytes() == pilot.read_bytes()
    assert len(read(pilot)) == 42
    tests = re.findall(r"^test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;", log, re.M)
    targets = set(re.findall(r"Running tests/(\w+)\.rs ", log))
    checks = {"gui_pairs", "bond_events", "rate_restart"}
    assert targets in (checks, checks | {"pair", "fiber", "surface"})
    assert len(tests) == len(targets) + 1 and "Finished `dev`" in log
    passed, ignored = [sum(map(int, counts)) for counts in zip(*tests)]
    rows = read(output("cpu.tsv"))
    assert len(rows) == 24 and len({r["cpu"] for r in rows}) == 1
    for case, steps in WORK.items():
        assert f"MATCH {case} 14 files across eight runs\n" in log
        run = [r for r in rows if r["case"] == case]
        assert len(run) == 8
        samples = {"before": [], "after": []}
        for i, row in enumerate(run):
            block, order = divmod(i, 2)
            engine = ("after", "before")[(block + order) % 2]
            assert (int(row["block"]), int(row["order"]), row["engine"]) == (block, order, engine)
            assert int(row["steps"]) == steps
            ns = int(row["nanoseconds"])
            assert ns > 0 and int(row["user_us"]) > 0 and int(row["sys_us"]) >= 0
            assert (f"RUN {case}_{block}_{engine} 0 {ns/1e9} CPU us "
                    f"{row['user_us']} {row['sys_us']}\n") in log
            if block:
                samples[engine].append(ns)
        before, after = samples.values()
        t0, t1 = median(before), median(after)
        assert f"RESULT {case} median seconds before {t0/1e9} after {t1/1e9} " in log
        print(job, passed, ignored, case, t0, t1, f"{100*(t1/t0-1):+.2f}",
              min(before), max(before), min(after), max(after), sep="\t")


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) < 2:
        raise SystemExit("Run python3 -B rust/tools/check_cpu_changes.py REPORT_DIRECTORY [...]")
    print("job\tpassed\tignored\tcase\tbefore_ns\tafter_ns\tchange_percent\t"
          "before_min_ns\tbefore_max_ns\tafter_min_ns\tafter_max_ns")
    for name in sys.argv[1:]:
        root = Path(name)
        jobs = [r["job"] for r in read(root / "queue.tsv") if r["test"] == "cpu_compare"]
        assert jobs
        for job in jobs:
            check(root, job)
