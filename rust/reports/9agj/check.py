"""Reconcile the rotated four-program comparison against the frozen outputs."""
import csv
from collections import defaultdict
from hashlib import sha256
from pathlib import Path
import re
from statistics import median

HERE = Path(__file__).resolve().parent
RELEASE = "6139f18217fd2c162c96b1689edbff50105455f8"
DEVELOPMENT = "2d0def1663029a685d517b34128f9b92e81082f1"
START = "8fb33ad5874a210c585d7078c44b7a10a8f364d9"
WORK = {"planar": 2000, "sphere": 1000, "catalyst": 12000}
ENGINES = ["cpp", "rust", "release", "initial"]


def read(name):
    with (HERE / name).open() as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def manifest(name):
    rows = read(name + ".input-hashes.tsv")
    data = {(r["group"], r["file"]): r["sha256"] for r in rows}
    assert len(rows) == len(data)
    return data


def stamp(row):
    return tuple(row[k] for k in ("counts_sha256", "final_sha256", "raw_frames", "final_row"))


def verify_changes(programs):
    """Connect each incremental comparison to the two timed development builds."""
    before = programs["engine", "initial"]
    revision = START
    for stage in ("9afl", "9afm", "9afo", "9afp", "9afs", "9aft", "9afv", "9afw", "9afx", "9afy"):
        folder = HERE.parent / stage
        request, = read(f"../{stage}/queue.tsv")
        job = request["job"]
        opts = dict(entry.split("=", 1) for entry in request["variables"].split(","))
        assert opts["BASE_REV"] == revision and request["test"] == "cpu_compare"
        log = (folder / f"{job}.log.txt").read_text()
        assert f'Before {revision} After {opts["REVISION"]}\n' in log
        assert re.findall(r"^before ([a-f0-9]{64})$", log, re.M) == [before]
        after, = re.findall(r"^after ([a-f0-9]{64})$", log, re.M)
        assert after != before
        revision, before = opts["REVISION"], after
    assert revision == "2d0def1663029a685d517b34128f9b92e81082f1" and before == programs["engine", "rust"]


def verify():
    request, = read("queue.tsv")
    receipt, = read("receipts.tsv")
    job = request["job"]
    options = dict(x.split("=", 1) for x in request["variables"].split(","))
    assert options["START_REV"] == START
    assert options["RELEASE_REV"] == RELEASE and options["MEASURE"] == "1"
    assert options["REVISION"] == DEVELOPMENT and options["CASE"] == "cpu_review"
    assert request["test"] == receipt["test"] == "cpu_review"
    assert (receipt["job"], receipt["state"], receipt["exit"], receipt["queue"]) == \
        (job, "F", "0", request["queue"])
    for line in (HERE / "logs.sha256").read_text().splitlines():
        digest, name = line.split("  ", 1)
        assert sha256((HERE / name).read_bytes()).hexdigest() == digest
    log = (HERE / f"{job}.log.txt").read_text()
    host, = read("scheduling/hosts.tsv")
    samples = read("scheduling/decisions.tsv")
    assert len(samples) == 5 and {r["queue"] for r in samples} == {
        "maggard", "capybara", "craven", "kevlishvili", "zeke"}
    assert all(r["job"] == job and r["selected"] == request["queue"] for r in samples)
    assert host["job"] == job and host["queue"] == request["queue"]
    assert host["host"] == log.splitlines()[0] == "n046"
    actual, = read("scheduling/allocations.tsv")
    assert actual["queue"] == host["queue"] and actual["job"] == job
    assert actual["exec_host"].split("/")[0] == host["host"]
    assert "select=" + actual["request"] == host["selection"] + ":host=" + host["host"]
    assert int(host["idle_cpus"]) == 128 and host["queue"] == "craven"
    assert (HERE / f"{job}.hardware.txt").read_text() in log
    assert "Pinned core 0 repeated True" in log
    assert f'Release {RELEASE} Candidate {options["REVISION"]}' in log
    assert f"Starting revision {START}" in log
    assert options["START_REPORT"] == "9afj/376869"
    assert "Starting measurement 9afj/376869" in log
    assert "MATCH all 630 Rust output checks and all upstream count and coordinate digests" in log
    for case in WORK:
        assert log.count(f"MATCH duplicate scheduled endpoint {case} ") == 5
    assert log.endswith("PASS representative CPU times and repeatability\nexit=0\n")
    checks = {r["test"]: r for r in read("../9agi/queue.tsv")}
    assert all(r["variables"].split(",")[0] == "REVISION=" + options["REVISION"]
               for r in checks.values())
    candidate = checks["candidate"]["job"]
    current = manifest(job)
    baseline = manifest("../9adz/376277")
    expected = {k: v for k, v in baseline.items() if k[0] != "engine"}
    expected.update({("engine", "cpp"): baseline["engine", "cpp"],
                     ("engine", "release"): baseline["engine", "rust"]})
    programs = (HERE.parent / "9agi" / f"{candidate}.binaries.sha256").read_text()
    expected["engine", "rust"] = next(line.split()[0] for line in programs.splitlines()
                                      if line.endswith("/nerdss-rs"))
    expected["engine", "initial"] = manifest("../9afj/376869")["engine", "rust"]
    assert current == expected
    verify_changes(current)
    prior = {}
    for r in read("../9adz/376277.cpu.tsv"):
        if r["engine"] in {"cpp", "rust"}:
            assert prior.setdefault((r["case"], r["engine"]), stamp(r)) == stamp(r)
    output = {(r["case"], tag, str(block), r["path"]): r["matched_sha256"]
              for r in read("../9adr/376254.agreement.tsv")
              for tag in ("rust", "release", "initial") for block in range(5)}
    evidence = read(job + ".agreement.tsv")
    assert len(evidence) == len(output) == 630
    assert {(r["case"], r["engine"], r["block"], r["path"]): r["sha256"]
            for r in evidence} == output

    rows = read(job + ".cpu.tsv")
    assert len(rows) == 60 and {r["cpu"] for r in rows} == {"0"}
    times = defaultdict(list)
    schedule = defaultdict(list)
    for r in rows:
        case, tag, block = r["case"], r["engine"], int(r["block"])
        assert r["exit"] == "0" and int(r["steps"]) == WORK[case]
        assert tag in ENGINES and 0 <= block <= 4
        assert stamp(r) == prior[case, "rust" if tag in {"release", "initial"} else tag]
        assert int(r["user_us"]) > 0 and int(r["sys_us"]) >= 0 and int(r["wall_ns"]) > 0
        elapsed = int(r["wall_ns"]) / 1e9
        assert (f"RUN {case}_{tag}_{block} 0 {elapsed} CPU us "
                f"{r['user_us']} {r['sys_us']}\n") in log
        schedule[case, block].append((int(r["order"]), tag))
        if block:
            times[case, tag].append(elapsed)
    for case in WORK:
        for block in range(5):
            shift = max(0, block - 1)
            assert schedule[case, block] == list(enumerate(ENGINES[shift:] + ENGINES[:shift]))
    summary = read(job + ".summary.tsv")
    assert {(r["case"], r["engine"]) for r in summary} == set(times)
    assert len(summary) == len(times) == 12
    for r in summary:
        case, tag = r["case"], r["engine"]
        data = times[case, tag]
        assert int(r["runs"]) == len(data) == 4
        assert int(r["steps"]) == WORK[case]
        assert [float(r[k]) for k in ("min_s", "median_s", "max_s")] == \
            [min(data), median(data), max(data)]
        assert float(r["cpp_over_engine"]) == median(times[case, "cpp"]) / median(data)
    print("case\tcpp_s\trelease_s\tstart_s\tdevelopment_s\tchange_start_pct\t"
          "change_release_pct\tdevelopment_over_cpp")
    for case in WORK:
        cpp, dev, old, initial = [median(times[case, engine]) for engine in ENGINES]
        print(case, f"{cpp:.6f}", f"{old:.6f}", f"{initial:.6f}", f"{dev:.6f}",
              f"{100*(dev/initial-1):+.2f}", f"{100*(dev/old-1):+.2f}",
              f"{dev/cpp:.3f}", sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Run without -O")
    verify()
