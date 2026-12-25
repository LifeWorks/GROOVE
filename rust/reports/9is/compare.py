"""Check P9 component histories and all P11 cells with only archived data."""
import csv
from pathlib import Path
import re
import subprocess
import sys

root = Path(__file__).resolve().parent
if not __debug__:
    raise SystemExit("enable assertions")


def rows(path):
    with (root/path).open() as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def physical(path):
    return [{k: v for k, v in r.items() if k != "host" and not k.endswith("_ns")}
            for r in rows(path)]


def verify():
    jobs = {r["test"]: r for r in rows("queue.tsv")}
    receipts = rows("receipts.tsv")
    assert len(jobs) == len(receipts) == 17
    failures = {"regions": "101", "serial_ci": "101", "workers": "124", "fixed_workers": "124"}
    variants = ("baseline", "workers", "optimized")
    timed = ("baseline", "workers_retry", "fixed_workers_retry")
    folders = dict(zip(timed, variants))
    for record in receipts:
        label = record["test"]
        job = jobs[label]
        assert all(job[k] == record[k] for k in ("test", "job", "queue"))
        assert record["state"] == "F" and record["exit"] == failures.get(label, "0")
        folder = root/folders.get(label, "")
        log = (folder/(job["job"]+".log.txt")).read_text()
        assert log.splitlines()[0] == "Testing "+job["variables"].split(",")[0].split("=")[1]
        assert log.rstrip().endswith("exit="+record["exit"])
        if label in ("regions", "serial_ci"):
            assert "reversed_worker_ranges_commit_only_the_final_region_proposals" in log
            assert "left: 14" in log and "right: 2" in log
        if label in ("workers", "fixed_workers"):
            assert "Hardware probe failed before sampling" in log
            assert "strong-1-" not in log
            assert jobs[label+"_retry"]["variables"] == job["variables"]
        if label in ("fixed_regions", "fixed_serial_ci", "fixed_functional", "functional"):
            tests = sum(map(int, re.findall(r"test result: ok\. (\d+) passed", log)))
            assert tests == {"fixed_regions": 9, "fixed_serial_ci": 767}.get(label, 660)
    assert len({jobs[t]["variables"].split(",")[1] for t in timed}) == 1
    controls = {}
    summary = []
    for variant in variants:
        path = root/variant
        if variant != "baseline":
            for filename in ("rigid_rates.tsv", "control.tsv", "replay.tsv"):
                assert (path/filename).read_bytes() == (root.parent/"9iq"/filename).read_bytes()
        for name in ("steps.tsv", "timings.tsv", "collectives.tsv"):
            data = physical(path/name)
            assert controls.setdefault(name, data) == data, (variant, name)
        assert (path/"hardware.txt").read_bytes() == (root/"baseline/hardware.txt").read_bytes()
        assert (path/"allocation.txt").read_bytes() == (root/"baseline/allocation.txt").read_bytes()
        for ranks in (1, 2, 4):
            for threads in (1, 2):
                tag = f"{ranks}-{threads}.txt"
                assert (path/("binding-"+tag)).stat().st_size > 0
                hosts = (path/("placement-"+tag)).read_text().split()
                assert hosts == ["n045"]*min(ranks, 2) + ["n046"]*max(ranks-2, 0)
        report = subprocess.check_output([sys.executable, "-B", root/"check.py", path])
        assert report == (path/"summary.tsv").read_bytes()
        summary.append(rows(path/"summary.tsv"))
    assert all(len(s) == 12 for s in summary)
    print("series\tranks\tthreads\tN\tbaseline_ms\tworkers_ms\toptimized_ms"
          "\tbaseline_over_optimized\tworkers_over_optimized\tbaseline_efficiency"
          "\toptimized_efficiency\tcommunication_pct\twait_pct")
    for triple in zip(*summary):
        signature = [tuple(r[k] for k in ("series", "ranks", "threads", "N")) for r in triple]
        assert len(set(signature)) == 1
        a, b, c = [float(r["median_ms"]) for r in triple]
        print(*signature[0], f"{a:.3f}", f"{b:.3f}", f"{c:.3f}", f"{a/c:.4f}", f"{b/c:.4f}",
              triple[0]["efficiency"], triple[2]["efficiency"], triple[2]["communication_pct"],
              triple[2]["wait_pct"], sep="\t")


if __name__ == "__main__":
    verify()
