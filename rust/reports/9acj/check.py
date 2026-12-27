"""Recompute G0-G2 evidence from the archived files. No CUDA installation needed."""
from collections import defaultdict
import csv
from hashlib import sha256
from pathlib import Path
import re
from statistics import median

here = Path(__file__).resolve().parent
modes = ("serial", "rayon4", "rayon16", "rayon32", "cuda")
phases = ("prepare", "upload", "sort", "enumerate", "download")


def table(filename, delimiter="\t"):
    with (here / filename).open() as f:
        return list(csv.DictReader(f, delimiter=delimiter))


def hashes(filename):
    result = {}
    for line in (here / filename).read_text().splitlines():
        digest, name = line.split("  ", 1)
        assert re.fullmatch("[a-f0-9]{64}", digest) and name not in result
        result[name] = digest
    return result


def receipts():
    queue = {r["job"]: r for r in table("queue.tsv")}
    jobs = table("receipts.tsv")
    assert len(jobs) == 4
    assert set(queue) == {r["job"] for r in jobs} == {"375898", "375906", "375912", "375913"}
    logs = {}
    for row in jobs:
        job = row["job"]
        log = (here / f"{job}.log.txt").read_text()
        rev = queue[job]["variables"].split(",")[0].split("=")[1]
        assert rev in log.splitlines()[0] and log.rstrip().endswith("exit=0")
        assert (row["state"], row["exit"], row["queue"]) == ("F", "0", queue[job]["queue"])
        choices = [r for r in table("scheduling/decisions.tsv") if r["job"] == job]
        assert {r["queue"] for r in choices} == {"maggard", "craven", "capybara", "kevlishvili", "zeke"}
        assert all(r["selected"] == row["queue"] for r in choices)
        if job != "375906":
            assert any(r["job"] == job and r["host"] == log.splitlines()[1]
                       and r["queue"] == row["queue"] and int(r["free_gpus"]) >= 1
                       and int(r["free_cpus"]) >= int(row["cores"])
                       for r in table("scheduling/devices.tsv"))
        logs[job] = log
    fp64 = re.findall(r"FP64 trial \d+ time_ms \S+ GFLOP_s (\S+)", logs["375898"])
    assert len(fp64) == 4 and median(map(float, fp64[1:])) == 1479.783
    assert "8 passed; 0 failed" in logs["375906"]
    return logs


def check_outputs(job, size):
    manifest = hashes(job + ".manifest.sha256")
    if size == 2000:
        inputs = hashes("../9ach/inputs.sha256")
        digests = {r["file"]: r["rust_sha256"] for r in table("../9ach/files.tsv") if r["case"] == "pair"}
        assert len(inputs) == 9 and len(digests) == 12
    else:
        inputs = hashes(job + ".inputs.sha256")
        digests = {r["file"]: r["sha256"] for r in table(job + ".files.tsv")}
        assert len(inputs) == 3 and len(digests) == 11
        old = [r for r in table("../e2e89a33e784/scale.tsv")
               if r["particles"] == "100000" and r["steps"] == "64"]
        assert len(old) == 18 and {r["sha256"] for r in old} == {digests["restart.rsdat"]}
    assert inputs.items() <= manifest.items()
    items = table(job + ".outputs.tsv")
    assert len(items) == 20 and {r["run"] for r in items} == {f"{m}-{i}" for m in modes for i in range(4)}
    assert all(int(r["files"]) == len(digests) and r["restart_sha256"] == digests["restart.rsdat"]
               for r in items)
    name = job + ".counts.csv"
    assert sha256((here / name).read_bytes()).hexdigest() == digests["copy_numbers_time.dat"]
    counts = table(name, ",")
    assert len(counts) == (21 if size == 2000 else 2)
    for row in counts:
        bound = int(row["A(a!1).R(r!1)"])
        assert 0 <= bound <= size // 2
        assert int(row["A(a)"]) == int(row["R(r)"]) == size // 2 - bound
    assert bound == (119 if size == 2000 else 213)


def check_runs(job, size, log):
    by_case = defaultdict(list)
    for row in table(job + ".runs.tsv"):
        case, n, mode = row["case"], int(row["sites"]), row["mode"]
        by_case[case, n, mode].append(row)
        expected_batches = (3998 if size == 2000 else 128) if case == "binding" else 1
        assert int(row["batches"]) == (expected_batches if mode == "cuda" else 0)
        times = [int(row[key + "_ns"]) for key in phases]
        assert min(times) >= 0 and sum(times) <= int(row["wall_ns"])
        assert (sum(times) > 0) == (int(row["candidates"]) > 0) == (mode == "cuda")
        if case == "binding":
            assert f"trajectory runs/{mode}-{row['rep']} wall_ns={row['wall_ns']} batches={row['batches']}\n" in log
    summaries = table(job + ".summary.tsv")
    cases = {("binding", size)}
    if size == 2000:
        cases.update((k, n) for k in ("sparse", "dense") for n in (10_000, 100_000, 1_000_000))
    assert len(cases) == len(summaries)
    setup = int(re.search(r"setup_ns=(\d+)", log)[1]) / 1e6
    for summary in summaries:
        case, n = summary["case"], int(summary["sites"])
        cases.remove((case, n))
        times = {}
        for mode in modes:
            group = by_case.pop((case, n, mode))
            assert [int(r["rep"]) for r in group] == list(range(4))
            times[mode] = median(int(r["wall_ns"]) for r in group[1:]) / 1e6
            assert times[mode] == float(summary[mode + "_ms"])
        assert {r["candidates"] for r in group} == {summary["candidates"]}
        for phase in phases:
            assert median(int(r[phase + "_ns"]) for r in group[1:]) / 1e6 == float(summary[phase + "_ms"])
        best = min(modes[:-1], key=times.get)
        assert summary["best_cpu"] == best
        assert float(summary["best_cpu_over_cuda"]) == times[best] / times["cuda"]
        if case == "binding":
            print(f"{n:,} sites, best {best} {times[best]:.3f} ms, CUDA {times['cuda']:.3f} ms, "
                  f"plus measured setup {times['cuda'] + setup:.3f} ms")
        else:
            assert f"verified sites={n} candidates={summary['candidates']} contacts=" in log
    assert not cases and not by_case
    verified = [tuple(map(int, p)) for p in re.findall(r"verified sites=(\d+) candidates=(\d+) contacts=(\d+)", log)]
    assert verified[:3] == [(6, 6, 5), (6, 10, 9), (48, 1128, 1128)]
    if size == 2000:
        assert [v[2] for v in verified[3:]] == [344, 3318, 32594, 2539, 26039, 260268]
    else:
        assert verified[3:] == [(7, 2, 2)]


if __name__ == "__main__":
    logs = receipts()
    assert hashes("375912.binaries.sha256")["search.ptx"] == hashes("375913.binaries.sha256")["search.ptx"]
    assert hashes("375912.manifest.sha256")["source/rust/cuda/src/search.cu"] == \
        hashes("375913.manifest.sha256")["source/rust/cuda/src/search.cu"]
    for job, size in [("375912", 2000), ("375913", 100000)]:
        check_outputs(job, size)
        check_runs(job, size, logs[job])
    print("4 receipts, 160 runs, 8 timing summaries, 40 output inventories and both historical checkpoints agree")
