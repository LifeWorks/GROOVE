"""Audit the 0.3.1 archives, installer and example records without running GROOVE."""
import argparse
from collections import Counter
import csv
from hashlib import sha256
from pathlib import Path
import re
import sys
import tarfile

HERE = Path(__file__).resolve().parent
BUILD = "87ceb397f9e5754ccc2fbaf519a85d7d76ee469e"
BINARY = f"nerdss-rs-{BUILD[:12]}-x86_64-unknown-linux-gnu"
SOURCE = f"nerdss-parallel-{BUILD[:12]}.tar.gz"
FILES = {"serial": BINARY + ".tar.gz", "ompi4": BINARY + "-ompi4.tar.gz",
         "ompi5": BINARY + "-ompi5.tar.gz", "source4": SOURCE, "source5": SOURCE}
VERSIONS = {"4": "4.1.8", "5": "5.0.8"}
sys.path.insert(0, str(HERE.parents[1] / "tools"))
from extended_checks import results


def rows(name):
    with (HERE / name).open() as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def sums(text):
    pairs = {}
    for line in text.splitlines():
        digest, path = line.split("  ", 1)
        assert re.fullmatch("[0-9a-f]{64}", digest) and path not in pairs
        pairs[path] = digest
    return pairs


def verify():
    for name, digest in sums((HERE / "logs.sha256").read_text()).items():
        assert sha256((HERE / name).read_bytes()).hexdigest() == digest, name
    requests = {r["job"]: r for r in rows("queue.tsv")}
    receipts = {r["job"]: r for r in rows("receipts.tsv")}
    assert requests.keys() == receipts.keys()
    inventory = rows("scheduling/decisions.tsv")
    accepted = {}
    for job, request in requests.items():
        test = request["test"]
        record = receipts[job]
        assert record["state"] == "F" and record["queue"] == request["queue"]
        decisions = [r for r in inventory if r["job"] == job]
        assert {r["queue"] for r in decisions} == {"zeke", "maggard", "rose", "craven", "capybara", "kevlishvili"}
        assert any(r["queue"] == record["queue"] and int(r["eligible_nodes"]) >= int(r["requested_nodes"])
                   for r in decisions)
        log = (HERE / f"{job}.log.txt").read_text()
        assert record["exit"] == "0" and log.splitlines()[-1] == "exit=0", job
        assert test not in accepted
        accepted[test] = job, log
        if test == "mpi_examples":
            assert "PASS auto openmpi4/gcc/4.1.8" in log and "PASS auto openmpi/5.0.8" in log
            assert "PASS Bash direct 4 to 2" in log
            assert "PASS two-host PBS hybrid and direct restart match" in log
            continue
        assert "REVISION=" + BUILD in request["variables"] and BUILD in log
        assert "nerdss-rs v0.3.1" in log
    assert accepted.keys() == (set(FILES) | {"install", "mpi_examples"})
    install, log = accepted["install"]
    tests = HERE / f"{install}.tests.log.txt"
    reference = HERE.parent / "9agk/377070.tests.log.txt"
    assert Counter(results(tests)) == Counter(results(reference))
    assert re.findall(r"^test rust/src/lib.rs - .* ok$", tests.read_text(), re.M) == \
        re.findall(r"^test rust/src/lib.rs - .* ok$", reference.read_text(), re.M)
    totals = re.findall(r"^test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;",
                        tests.read_text(), re.M)
    assert [sum(map(int, col)) for col in zip(*totals)] == [1075, 0, 63]
    assert "Clean checkout, installed simulation, split restart and analysis passed" in log
    snapshots = re.findall(r"^([a-f0-9]{64})  .*/(?:continuous|second)/restart.rsdat$", log, re.M)
    assert len(snapshots) == 2 and len(set(snapshots)) == 1
    assert (HERE / f"{install}.counts.csv").read_bytes() == (HERE.parent / "9agk/377070.counts.csv").read_bytes()
    tools = {name: digest for digest, name in
             re.findall(r"^([a-f0-9]{64})  .*/install/bin/(nerdss-\S+)$", log, re.M)}
    assert set(tools) == {"nerdss-rs", "nerdss-data"}
    archives = sums((HERE / "SHA256SUMS").read_text())
    assert set(archives) == set(FILES.values())
    for kind, name in FILES.items():
        job, log = accepted[kind]
        assert archives[name] + "  " + name in log.splitlines()
        if kind.startswith("source"):
            assert "PASS offline serial, Rayon, MPI and hybrid directories with Open MPI " + VERSIONS[kind[-1]] in log
            assert log.count("test result: ok.") == 2
            continue
        assert "PASS packaged 1.4 continuation from step 4" in log
        if kind == "serial":
            assert "Verified serial binaries without MPI" in log
            for model in ("planar", "sphere", "catalyst"):
                actual = sums((HERE / f"{job}.{model}.sha256").read_text())
                expected = sums((HERE.parent / f"9agk/377071.{model}.sha256").read_text())
                assert actual == expected and len(actual) == 14
                assert f"PASS packaged {model} 14 files from 9agj/377057" in log
        else:
            version = VERSIONS[kind[-1]]
            assert f"Verified Open MPI {version} and bin/nerdss-rs-mpi" in log
            assert f"This package requires Open MPI {kind[-1]}." in log
            assert f"PASS Open MPI {version} package replay, restart, rank counts, histogram and CIF merge" in log
            if kind == "ompi5":
                assert "PASS Fish package example matches serial" in log
    print("Installer, 1075 passed tests, 42 original outputs, documented examples and package replays verified")
    return tools, archives


def downloads(folder, tools, digests):
    assert (folder / "SHA256SUMS").read_bytes() == (HERE / "SHA256SUMS").read_bytes()
    for name, expected in digests.items():
        path = folder / name
        assert sha256(path.read_bytes()).hexdigest() == expected
        root = name[:-len(".tar.gz")] + "/"
        checksums, data = {}, {}
        with tarfile.open(path, "r:gz") as archive:
            for member in archive:
                if not member.isfile():
                    continue
                assert member.name.startswith(root)
                key = member.name[len(root):]
                assert "./" + key not in checksums
                raw = archive.extractfile(member).read()
                checksums["./" + key] = sha256(raw).hexdigest()
                if key.endswith((".toml", ".md", ".txt")) or key in ("SHA256SUMS", "REVISION", "OPENMPI_MAJOR"):
                    data[key] = raw
        del checksums["./SHA256SUMS"]
        assert sums(data["SHA256SUMS"].decode()) == checksums
        assert "./LICENSE" in checksums
        crates = ["rust", "rust/mpi"]
        prefix = ""
        if name == SOURCE:
            assert data["REVISION"].decode().strip() == BUILD
            assert {"REBUILD.md", ".cargo/config.toml"} <= data.keys()
            assert any(k.startswith("./vendor/") for k in checksums)
            crates += ["rust/rayon", "rust/hybrid"]
        else:
            prefix = "src/"
            info = data["BUILD.txt"].decode()
            assert info.splitlines()[0] == "Source revision " + BUILD
            assert "host: x86_64-unknown-linux-gnu" in info
            programs = {"./bin/" + tool for tool in tools}
            if name == FILES["serial"]:
                assert "MPI runtime none" in info
            else:
                major = data["OPENMPI_MAJOR"].decode().strip()
                assert name == FILES["ompi" + major]
                assert "Open MPI " + VERSIONS[major] in info
                assert f"requires Open MPI {major}" in data["README.txt"].decode()
                assert "./check-mpi.sh" in checksums
                programs.add("./bin/nerdss-rs-mpi")
            assert {key for key in checksums if key.startswith("./bin/")} == programs
            for tool, digest in tools.items():
                assert checksums["./bin/" + tool] == digest, (name, tool)
        assert "./" + prefix + "rust/mpi/openmpi.sh" in checksums
        for crate in crates:
            assert 'version = "0.3.1"' in data[prefix + crate + "/Cargo.toml"].decode().splitlines()
        print("Verified", name, len(checksums), "files")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Run with assertions enabled")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archives", type=Path)
    args = parser.parse_args()
    verified = verify()
    if args.archives:
        downloads(args.archives, *verified)
