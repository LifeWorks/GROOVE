"""Reconcile the archived tree and PBS evidence without a simulation."""
import csv
from pathlib import Path
import re
import subprocess

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
REV = "1aae781f413aaafd7df0f3ccb1444148783f07bb"
ARCHIVE = "0b2fe8e9f0bf6c094efadc820ae33c0540df8092"


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, text=True)


def rows(name):
    with (HERE / name).open() as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def verify():
    assert git("rev-parse", "legacy-cpp-final^{commit}").strip() == ARCHIVE
    names = ["EXEs", "src", "include", "mpi_proto", "Makefile", "Makefile_old",
             "CMakeLists.txt", "Dockerfile"]
    old = git("ls-tree", "-r", "--name-only", ARCHIVE, "--", *names).splitlines()
    assert len(old) == 286
    assert not git("ls-tree", "-r", "--name-only", REV, "--", *names)
    git("diff", "--exit-code", ARCHIVE, REV + "^", "--", *names)
    git("diff", "--exit-code", "7a1c86ea24b90a72f7442249af3c839e76d18c6e", REV, "--",
        "rust/src", "rust/rayon/src", "rust/mpi/src", "rust/hybrid/src",
        "Cargo.lock", "rust/mpi/Cargo.lock", "rust/rayon/Cargo.lock", "rust/hybrid/Cargo.lock")
    changes = git("diff", "--unified=0", REV + "^", REV, "--", "*.md")
    links = re.findall(rf"\]\(https://github.com/LifeWorks/GROOVE/blob/{ARCHIVE}/([^\s#)]+)", changes)
    assert len(links) == 301 and set(links) <= set(old)

    manifest = rows("queue.tsv")
    receipts = rows("receipts.tsv")
    assert len(manifest) == len(receipts) == 6
    assert [j["job"] for j in manifest] == ["375853", "375854", "375856", "375859", "375860", "375861"]
    for req, got in zip(manifest, receipts):
        number = req["job"]
        status = "1" if number == "375853" else "0"
        assert all(req[k] == got[k] for k in ["test", "job", "queue"])
        assert got["state"] == "F" and got["exit"] == status
        rev = req["variables"].split(",")[0].split("=")[1]
        assert int(number) <= 375854 or rev == REV
        log = (HERE / f"{number}.log.txt").read_text()
        assert rev in log and log.rstrip().endswith("exit=" + status)
        if number == "375853":
            assert "FileNotFoundError" in log and "result/RESTARTS/rng_state1" in log
        if number == "375854":
            assert ARCHIVE in log and "Matched ten steps, five tables and ten random generator checkpoints" in log
        if number == "375856":
            assert "278 reference files, 2 bridge headers" in log
            assert "Clean checkout, installed simulation, split restart and analysis passed" in log
            hashes = re.findall(r"^([0-9a-f]{64})  .*/restart.rsdat$", log, re.M)
            assert len(hashes) == 2 and hashes[0] == hashes[1]
        if number in ("375859", "375860"):
            assert re.search(rf"^[0-9a-f]{{64}}  nerdss-.*{REV[:12]}.*\.tar\.gz$", log, re.M)
    results = re.findall(r"^test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;",
                         (HERE / "tests.log.txt").read_text(), re.M)
    assert len(results) == 29
    assert [sum(int(x) for x in column) for column in zip(*results)] == [1016, 0, 59]
    peers = rows("peer.tsv")
    assert len(peers) == 24
    assert {(int(r["ranks"]), int(r["peer"]), int(r["step"])) for r in peers} == {
        (n, k, t) for n in [2, 3, 4] for k in range(1, n) for t in range(1, 5)}
    print("Verified the archived engine, 301 references, six PBS receipts, serial checks and MPI peer matrix")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Run without -O")
    verify()
