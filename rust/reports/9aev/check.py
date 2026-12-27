"""Verify the recovered per-rank evidence for issue #637."""

import csv
from hashlib import sha256
from pathlib import Path
import re
import sys

HERE = Path(__file__).resolve().parent
FIX = "44de20b23b9d5e96f473b5e842466612dea64e83"
sys.path.insert(0, str(HERE.parents[1] / "tools"))
from rsmpi_profiles import ADAPTERS, table


def rows(name):
    with (HERE / name).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def verify():
    for manifest in ("logs.sha256", "profiles.sha256"):
        lines = (HERE / manifest).read_text().splitlines()
        if manifest == "profiles.sha256":
            assert len(lines) == 16
        for line in lines:
            digest, path = line.split("  ", 1)
            assert sha256((HERE / path).read_bytes()).hexdigest() == digest, path
    prior = HERE.parent / "9aet"
    original = (prior / "376513.log.txt").read_text()
    assert "collective_profile 3 collective_profile 0 allgather 26 12044074" in original
    assert "\nallgather 26 16253904\n" in original
    assert len(re.findall(r"^collective_profile \d+ allgather 26 \d+$", original, re.M)) == 5
    serial = (prior / "376513.binaries.sha256").read_text().splitlines()[0]
    assert serial.endswith("  nerdss-rs")
    inputs = rows("376513-376518.inputs.tsv")
    assert [r["job"] for r in inputs] == ["376513", "376517", "376518"]
    assert {r["shared_files"] for r in inputs} == {"2404"}
    assert len({r["shared_manifest_sha256"] for r in inputs}) == 1
    assert inputs[1]["manifest_sha256"] == inputs[2]["manifest_sha256"]
    assert inputs[0]["driver_sha256"] != inputs[1]["driver_sha256"]
    baseline = (HERE / "376513.serial.sha256").read_bytes()
    assert len(baseline.splitlines()) == 13 and b"./restart.rsdat\n" in baseline
    for entry in inputs:
        for name in ("serial", *ADAPTERS):
            assert (HERE / f"{entry['job']}.{name}.sha256").read_bytes() == baseline

    requests = rows("queue.tsv")
    receipts = {r["job"]: r for r in rows("receipts.tsv")}
    hosts = {r["job"]: r for r in rows("scheduling/hosts.tsv")}
    decisions = rows("scheduling/decisions.tsv")
    assert len(requests) == len(receipts) == len(hosts) == 2
    for request, (job, backend, version) in zip(requests, [
            ("376517", "ompi", "mpiexec (OpenRTE) 4.1.8"),
            ("376518", "mpich", "/mpich/ge/gcc/64/4.1.1")]):
        assert request["job"] == job and request["variables"] == f"REVISION={FIX},BACKEND={backend}"
        receipt = receipts[job]
        assert receipt["test"] == request["test"] == "rsmpi_" + backend
        assert receipt["state"] == "F" and receipt["exit"] == "0"
        assert hosts[job]["queue"] == request["queue"] == receipt["queue"]
        samples = [r for r in decisions if r["job"] == job]
        assert len(samples) == 5 and {r["queue"] for r in samples} == {
            "maggard", "craven", "capybara", "kevlishvili", "zeke"}
        assert {r["selected"] for r in samples} == {request["queue"]}
        log = (HERE / f"{job}.log.txt").read_text()
        assert log.splitlines()[:2] == [f"Testing {FIX} with {backend}", hosts[job]["host"]]
        assert log.endswith("Verified 40 collective records across two four-rank adapters\nexit=0\n")
        assert "Ran 3 tests in " in log and "\nOK\n" in log and "1 passed; 0 failed" in log
        assert version in (HERE / f"{job}.toolchain.txt").read_text()
        assert serial in (HERE / f"{job}.binaries.sha256").read_text().splitlines()
        for ranks in (1, 4):
            assert f"contract passed ranks={ranks} rounds=6 profiled_rounds=6" in log
        assert re.findall(r"^iteration 10, 5 particles, output .*/([^/\n]+)$", log, re.M) == [
            "serial", *ADAPTERS]
        result = table(HERE / "profiles" / job)
        assert result == (HERE / f"{job}.collectives.tsv").read_text()
        assert len(result.splitlines()) == 41
        # Independent expected totals for each rank of the archived box fixture.
        expected = {(exe, str(rank), family): "26" if family == "allgather" else "0"
                    for exe in ADAPTERS for rank in range(4)
                    for family in ("allgather", "gather", "scatter", "alltoall", "broadcast")}
        assert {(r["adapter"], r["rank"], r["family"]): r["calls"]
                for r in rows(job + ".collectives.tsv")} == expected
    print("Issue #637 verified across both MPI implementations, 80 records and 9 output trees")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Run without -O")
    verify()
