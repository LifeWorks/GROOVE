"""Check the 0.3.0 PBS results and optional GitHub release downloads."""
import argparse
from collections import Counter
import csv
from hashlib import sha256
from pathlib import Path
import re
import sys
import tarfile

HERE = Path(__file__).resolve().parent
BUILD = "666a5f326b9992c4dff231b829eb34122cac1f21"
BIN = f"nerdss-rs-{BUILD[:12]}-x86_64-unknown-linux-gnu"
FILES = {
    "377071": BIN + ".tar.gz",
    "377072": BIN + "-mpi.tar.gz",
    "377073": f"nerdss-parallel-{BUILD[:12]}.tar.gz",
}
sys.path.insert(0, str(HERE.parents[1] / "tools"))
from extended_checks import results
from rsmpi_profiles import table


def rows(name, delimiter="\t"):
    with (HERE / name).open() as f:
        return list(csv.DictReader(f, delimiter=delimiter))


def sums(text):
    pairs = {}
    for line in text.splitlines():
        digest, path = line.split("  ", 1)
        assert re.fullmatch("[0-9a-f]{64}", digest) and path not in pairs
        pairs[path] = digest
    return pairs


def jobs():
    for name, digest in sums((HERE / "logs.sha256").read_text()).items():
        assert sha256((HERE / name).read_bytes()).hexdigest() == digest, name
    requests = rows("queue.tsv")
    receipts = {r["job"]: r for r in rows("receipts.tsv")}
    actual = {r["job"]: r for r in rows("scheduling/allocations.tsv")}
    hosts = {r["job"]: r for r in rows("scheduling/hosts.tsv")}
    queues = rows("scheduling/decisions.tsv")
    assert len(queues) == 25 and len(requests) == 5
    assert set(receipts) == set(actual) == set(hosts) == set(FILES) | {"377070", "377074"}
    logs = {}
    for row in requests:
        job, queue = row["job"], row["queue"]
        assert row["variables"].split(",")[0] == "REVISION=" + BUILD
        receipt, host = receipts[job], hosts[job]
        assert receipt["test"] == row["test"] == host["test"]
        assert (receipt["state"], receipt["exit"]) == ("F", "0")
        assert queue == receipt["queue"] == actual[job]["queue"] == host["queue"]
        assert actual[job]["exec_host"].split("/")[0] == host["host"]
        assert "select=" + actual[job]["request"] == host["selection"] + ":host=" + host["host"]
        assert {r["queue"] for r in queues if r["job"] == job and r["selected"] == queue} == {
            "maggard", "capybara", "craven", "kevlishvili", "zeke"}
        log = (HERE / (job + ".log.txt")).read_text()
        assert BUILD in log and host["host"] in log.splitlines() and log.endswith("exit=0\n")
        assert "nerdss-rs v0.3.0" in log
        logs[job] = log
    assert len(logs) == 5
    return logs


def installation(log):
    tests = HERE / "377070.tests.log.txt"
    reference = HERE.parent / "9agi/377050.tests.log.txt"
    assert Counter(results(tests)) == Counter(results(reference))
    assert re.findall(r"^test rust/src/lib.rs - .* ok$", tests.read_text(), re.M) == \
        re.findall(r"^test rust/src/lib.rs - .* ok$", reference.read_text(), re.M)
    totals = re.findall(r"^test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;",
                        tests.read_text(), re.M)
    assert [sum(map(int, column)) for column in zip(*totals)] == [1075, 0, 63]
    restarts = re.findall(r"^(\w{64})  .*/(?:continuous|second)/restart.rsdat$", log, re.M)
    assert len(restarts) == 2 and len(set(restarts)) == 1
    assert "Clean checkout, installed simulation, split restart and analysis passed" in log
    data = rows("377070.counts.csv", ",")
    assert [float(r["Time (s)"]) for r in data] == [0, 1.7e-6, 3.9e-6]
    assert all(int(r["A(ser~U)"]) + int(r["A(ser~P)"]) == 108 for r in data)
    tools = {name: digest for digest, name in
             re.findall(r"^([a-f0-9]{64})  .*/install/bin/(nerdss-\S+)$", log, re.M)}
    assert set(tools) == {"nerdss-rs", "nerdss-data"}
    return tools


def verify():
    logs = jobs()
    tools = installation(logs["377070"])
    archives = sums((HERE / "SHA256SUMS").read_text())
    assert set(archives) == set(FILES.values())
    for job, name in FILES.items():
        assert archives[name] + "  " + name in logs[job].splitlines()
    for job in ("377071", "377072"):
        assert "PASS packaged 1.4 continuation from step 4" in logs[job]
    assert tools["nerdss-rs"] + "  " in logs["377071"]
    for model in ("planar", "sphere", "catalyst"):
        expected = {r["path"]: r["matched_sha256"] for r in rows("../9adr/376254.agreement.tsv")
                    if r["case"] == model}
        assert len(expected) == 14
        assert sums((HERE / f"377071.{model}.sha256").read_text()) == expected
        assert f"PASS packaged {model} 14 files from 9agj/377057" in logs["377071"]
    for job, modes in (
        ("377072", ("plane-mpi", "resumed-mpi", "assembly-mpi")),
        ("377073", ("serial", "threaded", "mpi", "hybrid")),
        ("377074", ("serial", "nerdss-rs-rsmpi", "nerdss-rs-rsmpi-hybrid")),
    ):
        for mode in modes:
            assert f"{job}.bcm11/{mode}\n" in logs[job], (job, mode)
    for n in (1, 4):
        assert f"contract passed ranks={n} rounds=6 profiled_rounds=6" in logs["377074"]
    assert sums((HERE / "377074.binaries.sha256").read_text())["nerdss-rs"] == tools["nerdss-rs"]
    assert table(HERE / "profiles") == (HERE / "377074.collectives.tsv").read_text()
    assert [r["calls"] for r in rows("377074.collectives.tsv") if r["family"] == "allgather"] == ["26"] * 8
    print("5 PBS jobs passed, 1,075 passes, 63 extended cases listed, identical step 39 restarts")
    print("42 packaged outputs, three archive digests and eight MPI rank logs verified")
    return tools, archives


def downloads(folder, tools, expected):
    assert (folder / "SHA256SUMS").read_bytes() == (HERE / "SHA256SUMS").read_bytes()
    for job, name in FILES.items():
        path = folder / name
        assert sha256(path.read_bytes()).hexdigest() == expected[name], name
        root = name[:-len(".tar.gz")] + "/"
        raw = {}
        with tarfile.open(path, "r:gz") as archive:
            for member in archive:
                if member.isfile():
                    assert member.name.startswith(root)
                    key = member.name[len(root):]
                    assert key not in raw
                    raw[key] = archive.extractfile(member).read()
        manifest = sums(raw.pop("SHA256SUMS").decode())
        assert manifest == {"./" + key: sha256(value).hexdigest() for key, value in raw.items()}
        assert "LICENSE" in raw
        source = "" if job == "377073" else "src/"
        workspaces = ["rust", "rust/mpi"]
        if job == "377073":
            assert raw["REVISION"].decode().strip() == BUILD
            assert {"REBUILD.md", ".cargo/config.toml"} <= raw.keys()
            workspaces += ["rust/rayon", "rust/hybrid"]
        else:
            info = raw["BUILD.txt"].decode()
            assert info.splitlines()[0] == "Source revision " + BUILD
            assert {"README.txt", "example/short.inp", "api/nerdss_rs/index.html"} <= raw.keys()
            programs = {"bin/" + tool for tool in tools}
            if job == "377072":
                assert "Open MPI 4.1.8" in info
                programs.add("bin/nerdss-rs-mpi")
            assert {key for key in raw if key.startswith("bin/")} == programs
            for tool, digest in tools.items():
                assert sha256(raw["bin/" + tool]).hexdigest() == digest
        for crate in workspaces:
            assert 'version = "0.3.0"' in raw[source + crate + "/Cargo.toml"].decode().splitlines()
        print("Verified", name, len(raw), "files")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Run without -O")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archives", type=Path, help="folder with all three archives and SHA256SUMS")
    args = parser.parse_args()
    verified = verify()
    if args.archives:
        downloads(args.archives, *verified)
