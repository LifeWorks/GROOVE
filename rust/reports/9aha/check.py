"""Read back the GROOVE command, installation, restart and archive evidence."""
import argparse
import csv
import re
import sys
import tarfile
from collections import Counter
from hashlib import sha256
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / "tools"))
from extended_checks import results  # noqa: E402

RUNTIMES = {"ompi4": "4.1.8", "ompi5": "5.0.8", "mpich": "4.1.1"}
QUEUES = {"craven", "zeke", "capybara", "kevlishvili", "maggard", "rose"}


def records(path):
    with (HERE / path).open() as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def hashes(text):
    pairs = {}
    for line in text.splitlines():
        digest, path = line.split("  ", 1)
        assert re.fullmatch("[0-9a-f]{64}", digest) and path not in pairs
        pairs[path] = digest
    return pairs


PRIOR = HERE.parent / "9agx"
SERIAL_LINKS = {"nerdss-rs": "groove"}
MPI_LINKS = {
    "nerdss-rs-mpi": "groove-mpi-native",
    "nerdss-rs-hybrid": "groove-hybrid-native",
    "nerdss-rs-rsmpi": "groove-mpi",
    "nerdss-rs-rsmpi-hybrid": "groove-hybrid",
}
PACKAGES = {
    "rust": "groove", "rust/rayon": "groove-rayon", "rust/rsmpi": "groove-mpi",
    "rust/mpi": "groove-mpi-native", "rust/hybrid": "groove-hybrid-native",
}


def accounting():
    jobs = {}
    receipts = {r["job"]: r for r in records("receipts.tsv")}
    choices = records("scheduling/decisions.tsv")
    submitted = {r["job"]: r["qsub"] for r in records("scheduling/submissions.tsv")}
    hosts = {r["job"]: r["host"].split("+") for r in records("scheduling/hosts.tsv")}
    for q in records("queue.tsv"):
        job, label = q["job"], q["test"]
        status = receipts.pop(job)
        assert status["state"] == "F" and status["queue"] == q["queue"]
        assert status["test"] == label and status["exit"] == "0", job
        assert {r["queue"] for r in choices if r["job"] == job and r["selected"] == q["queue"]} == QUEUES
        command = submitted.pop(job)
        assert command.endswith("-v " + q["variables"] + " " + q["script"])
        selected = hosts.pop(job)
        assert all("host=" + h in command for h in selected)
        log = (HERE / f"{job}.log.txt").read_text()
        assert log.splitlines()[-1] == "exit=0" and "groove v0.4.0" in log, job
        if label in ("examples", "tuning"):
            actual = [s.split() for s in (HERE / f"{job}.allocation.txt").read_text().splitlines()]
            assert len(actual) == 2 and sorted(actual) == sorted([["4", h] for h in selected])
        variables = dict(item.split("=", 1) for item in q["variables"].split(","))
        assert label not in jobs and variables["REVISION"] in log
        jobs[label] = job, variables, log
    assert not receipts and not submitted and not hosts
    return jobs


def commands():
    rows = records("../9agz/377336.commands.tsv")
    links = {**SERIAL_LINKS, **MPI_LINKS, "nerdss-rs-rayon": "groove-rayon"}
    expected = {**links, **{v: v for v in links.values()}}
    assert len(rows) == 12 and {r["command"]: r["canonical"] for r in rows} == expected
    assert len({r["checkpoint"] for r in rows}) == 1
    usage = records("../9agz/377336.usage.tsv")
    assert len(usage) == 12 and {r["command"] for r in usage} == set(expected)
    for row in usage:
        assert row["usage"].startswith(expected[row["command"]] + " -f FILE ")
    log = (HERE.parent / "9agz/377336.log.txt").read_text()
    assert "PASS default /usr/local/openmpi/5.0.8/bin/mpicc Open MPI 5.0.8" in log
    assert "PASS 12 commands and default cargo run matched all files" in log and log.endswith("exit=0\n")


def examples(jobs):
    job, args, log = jobs["examples"]
    assert "GROOVE_OPENMPI" not in args
    assert (HERE / f"{job}.selection.txt").read_text() == "rsmpi 5.0.8 groove-mpi\n"
    for match in ("PASS auto openmpi4/gcc/4.1.8", "PASS auto openmpi/5.0.8",
                  "PASS default Bash rsmpi Open MPI 5 from 4 ranks to 2",
                  "rsmpi 5.0.8 groove-hybrid", "PASS two-host PBS rsmpi hybrid and rank-changing restart match"):
        assert match in log
    checks = re.findall(r"^([a-f0-9]{64})  .*/(?:rest|hybrid)/restart.rsdat$", log, re.M)
    assert len(checks) == 2 and len(set(checks)) == 1
    job, args, log = jobs["tuning"]
    assert args["TEST_TUNING"] == "1" and "PASS both printed tuning layouts and Bash/Fish syntax" in log
    assert "rsmpi 4.1.8 groove-mpi" in log and "rsmpi 5.0.8 groove-hybrid" in log
    assert (HERE / f"{job}.events.tsv").read_bytes() == (PRIOR / "377268.events.tsv").read_bytes()
    event_rows = records(f"{job}.events.tsv")
    assert len(event_rows) == 66
    assert [list(r.values())[3:] for r in event_rows[:33]] == [list(r.values())[3:] for r in event_rows[33:]]
    for stack in RUNTIMES:
        resumed = HERE / (jobs["deploy_" + stack][0] + ".resume.fish")
        assert resumed.read_bytes() == (HERE / f"{job}.RSMPI_INSTALLATION-0.fish").read_bytes()
    assert ((HERE / (jobs["ompi5"][0] + ".package.fish")).read_bytes()
            == (HERE / (jobs["examples"][0] + ".1.fish")).read_bytes())


def installation(job, log):
    previous = PRIOR / "377309.tests.log.txt"
    tests = HERE / f"{job}.tests.log.txt"
    old, new = Counter(results(previous)), Counter(results(tests))
    assert not old - new, old - new
    assert new - old == Counter({(("tests/serial.rs", "groove_and_previous_command_share_the_same_help"), "ok"): 1})
    totals = re.findall(r"^test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;",
                        tests.read_text(), re.M)
    assert [sum(map(int, col)) for col in zip(*totals)] == [1079, 0, 63]
    assert "Clean checkout, installed simulation, split restart and analysis passed" in log
    checkpoints = re.findall(r"^([a-f0-9]{64})  .*/(?:continuous|second)/restart.rsdat$", log, re.M)
    old_log = (PRIOR / "377309.log.txt").read_text()
    assert len(checkpoints) == 2 and len(set(checkpoints)) == 1 and checkpoints[0] in old_log
    assert (HERE / f"{job}.counts.csv").read_bytes() == (PRIOR / "377309.counts.csv").read_bytes()
    tools = {name: digest for digest, name in re.findall(
        r"^([a-f0-9]{64})  .*/install/bin/(\S+)$", log, re.M)}
    assert set(tools) == {"groove", "nerdss-rs", "nerdss-data"}
    # Cargo installs the compatibility target separately. Archives use relative links.
    return {k: tools[k] for k in ("groove", "nerdss-data")}


def verify():
    for name, digest in hashes((HERE / "logs.sha256").read_text()).items():
        assert sha256((HERE / name).read_bytes()).hexdigest() == digest, name
    commands()
    jobs = accounting()
    rev = jobs["serial"][1]["REVISION"]
    assert re.fullmatch("[0-9a-f]{40}", rev)
    prefix = f"groove-{rev[:12]}-x86_64-unknown-linux-gnu"
    source = f"groove-parallel-{rev[:12]}.tar.gz"
    files = {"serial": prefix + ".tar.gz", "ompi4": prefix + "-ompi4.tar.gz",
             "ompi5": prefix + "-ompi5.tar.gz", "source4": source, "source5": source}
    assert set(jobs) == set(files) | {"install", "examples", "tuning"} | {"deploy_" + key for key in RUNTIMES}
    assert all(v["REVISION"] == rev for _, v, _ in jobs.values())
    examples(jobs)
    tools = installation(jobs["install"][0], jobs["install"][2])
    archives = hashes((HERE / "SHA256SUMS").read_text())
    assert set(archives) == set(files.values())
    sizes = {r["job"]: r for r in records("archive-sizes.tsv")}
    assert set(sizes) == {jobs[key][0] for key in files}
    for kind, name in files.items():
        job, variables, log = jobs[kind]
        assert archives[name] + "  " + name in log.splitlines()
        assert sizes[job]["file"] == name and sizes[job]["sha256"] == archives[name]
        assert sizes[job]["status"] == "v0.4.0 candidate"
        if kind in ("source4", "ompi4"):
            assert variables["GROOVE_OPENMPI"] == "4"
        else:
            assert "GROOVE_OPENMPI" not in variables
        if kind.startswith("source"):
            version = RUNTIMES["ompi" + kind[-1]]
            assert "PASS offline groove, Rayon, rsmpi, native and hybrid directories with Open MPI " + version in log
            assert log.count("test result: ok. 2 passed; 0 failed; 0 ignored;") == 4
            continue
        assert "PASS packaged 1.4 continuation from step 4" in log
        if kind == "serial":
            assert "Verified serial binaries without MPI" in log
            for model in ("planar", "sphere", "catalyst"):
                actual = hashes((HERE / f"{job}.{model}.sha256").read_text())
                expected = hashes((HERE.parent / f"9agx/377318.{model}.sha256").read_text())
                assert actual == expected and len(actual) == 14
                assert f"PASS packaged {model} 14 files from 9agj/377057" in log
        else:
            version = RUNTIMES[kind]
            assert f"Verified Open MPI {version} and bin/groove-mpi (rsmpi), hybrid and native fallbacks" in log
            assert f"GROOVE backend=both Open MPI {version} via " in log
            assert "PASS installed groove-mpi to groove-hybrid-native 2 ranks to 1" in log
            assert "PASS installed groove-mpi-native to groove-hybrid 2 ranks to 1" in log
            other = RUNTIMES["ompi5" if kind == "ompi4" else "ompi4"]
            mismatch = f"This package requires Open MPI {kind[-1]}. Selected {other}."
            assert mismatch in log and (HERE / f"{job}.mismatch.txt").read_text().strip() == mismatch
            assert f"PASS Open MPI {version} package replay, restart, rank counts, histogram and CIF merge" in log
            if kind == "ompi5":
                assert "PASS Fish package example matches serial" in log
    for stack, version in RUNTIMES.items():
        job, vars_, log = jobs["deploy_" + stack]
        assert vars_["BACKEND"] == stack and version in log and source in log
        assert vars_["SOURCE_JOB"] in {jobs[k][0] + ".bcm11" for k in ("source4", "source5")}
        assert "PASS fresh offline install, relocated plain and hybrid executables, Bash/Fish restart and two contact paths" in log
        assert "Vendored directories 44" in log
        assert f'{sizes[vars_["SOURCE_JOB"].split(".")[0]]["bytes"]} bytes ' in log
        binaries = hashes((HERE / f"{job}.binaries.sha256").read_text())
        assert set(binaries) == {"bin/nerdss-rs-rsmpi", "bin/nerdss-rs-rsmpi-hybrid",
                                 "bin/groove-mpi", "bin/groove-hybrid"}
        if stack != "mpich":
            for backend in ("native", "rsmpi"):
                assert f"GROOVE backend={backend} Open MPI {version} via" in log
            assert binaries["bin/nerdss-rs-rsmpi"] == binaries["bin/groove-mpi"]
            assert binaries["bin/nerdss-rs-rsmpi-hybrid"] == binaries["bin/groove-hybrid"]
        assert "bin/groove-hybrid" in (HERE / f"{job}.resume.fish").read_text()
        timings = records(f"{job}.install.tsv")
        linked = sorted(HERE.glob(f"{job}.*.ldd.txt"))
        assert len(linked) == 2 * len(timings)
        for path in linked:
            libraries = path.read_text()
            assert f"/{version}/lib/libmpi.so." in libraries
            assert "libclang" not in libraries and "not found" not in libraries
        assert {t["adapter"] for t in timings} == ({"portable"} if stack == "mpich" else {"native", "portable"})
        for t in timings:
            assert t["backend"] == stack and min(int(t[k]) for k in ("elapsed_ns", "binary_bytes")) > 0
    print("PASS 12 CLI names, 1079 tests, installed restart, 42 reference files, two guides and three portable installations")
    return rev, tools, archives


def distribution(folder, rev, tools, digests):
    assert (folder / "SHA256SUMS").read_bytes() == (HERE / "SHA256SUMS").read_bytes()
    assert {p.name for p in folder.glob("*.tar.gz")} == set(digests)
    locks = hashes((HERE.parent / "9agz/377336.locks.sha256").read_text())
    for name, expected in digests.items():
        path = folder / name
        assert sha256(path.read_bytes()).hexdigest() == expected
        sizes = [int(r["bytes"]) for r in records("archive-sizes.tsv") if r["file"] == name]
        assert sizes and set(sizes) == {path.stat().st_size}
        root = name[:-len(".tar.gz")] + "/"
        checksums, docs, links = {}, {}, {}
        prefix = "" if name.startswith("groove-parallel-") else "src/"
        mpi = "-ompi" in name
        with tarfile.open(path, "r:gz") as archive:
            for member in archive:
                if member.isdir():
                    continue
                assert member.name.startswith(root)
                key = member.name[len(root):]
                assert "./" + key not in checksums and key not in links
                if member.issym():
                    links[key] = member.linkname
                    continue
                assert member.isfile()
                raw = archive.extractfile(member).read()
                checksums["./" + key] = sha256(raw).hexdigest()
                if key in ("SHA256SUMS", "REVISION", "OPENMPI_MAJOR", "BUILD.txt", "README.txt", "REBUILD.md") or (
                        key.startswith(prefix + "rust/") and key.endswith("/Cargo.toml")):
                    docs[key] = raw.decode()
                if key.startswith("bin/"):
                    assert member.mode & 0o111
        expected_links = {}
        if prefix:
            expected_links = {**SERIAL_LINKS, **(MPI_LINKS if mpi else {})}
        assert links == {"bin/" + alias: binary for alias, binary in expected_links.items()}, links
        for alias, binary in links.items():
            checksums["./" + alias] = checksums["./bin/" + binary]
        del checksums["./SHA256SUMS"]
        assert hashes(docs["SHA256SUMS"]) == checksums
        assert "./LICENSE" in checksums
        if not prefix:
            assert docs["REVISION"].strip() == rev
            assert "groove-mpi-native" in docs["REBUILD.md"]
        else:
            info = docs["BUILD.txt"]
            assert info.splitlines()[0] == "Source revision " + rev and "host: x86_64-unknown-linux-gnu" in info
            programs = set(tools) | set(expected_links) | set(expected_links.values())
            if not mpi:
                assert "MPI runtime none" in info and "./check-mpi.sh" not in checksums
            else:
                major = docs["OPENMPI_MAJOR"].strip()
                assert name.endswith("-ompi" + major + ".tar.gz")
                assert "Open MPI " + RUNTIMES["ompi" + major] in info
                assert "MPI backend rsmpi (default), native (explicit fallback)" in info
                assert f"requires Open MPI {major}" in docs["README.txt"]
                assert "./check-mpi.sh" in checksums
            assert {key[6:] for key in checksums if key.startswith("./bin/")} == programs
            for tool, digest in tools.items():
                assert checksums["./bin/" + tool] == digest, (name, tool)
        if mpi or not prefix:
            assert "./" + prefix + ".cargo/config.toml" in checksums
            for pkg in ("mpi-0.8.2", "mpi-sys-0.2.4", "bindgen-0.72.1", "clang-sys-1.9.1"):
                assert f"./{prefix}vendor/{pkg}/Cargo.toml" in checksums
        for doc in ("mpi/openmpi.sh", "mpi/install.sh", "MPI_COMPATIBILITY.md", "MPI_TUNING_GUIDE.md",
                    "RSMPI_INSTALLATION.md", "releases/v0.4.0.md"):
            assert "./" + prefix + "rust/" + doc in checksums
        for crate, package in PACKAGES.items():
            manifest = docs[prefix + crate + "/Cargo.toml"].splitlines()
            assert 'version = "0.4.0"' in manifest and f'name = "{package}"' in manifest
            lock = "Cargo.lock" if crate == "rust" else crate + "/Cargo.lock"
            assert checksums["./" + prefix + lock] == locks[lock]
        print(f"PASS {name} {path.stat().st_size} bytes, {len(checksums)} entries including {len(links)} links")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archives", type=Path)
    args = parser.parse_args()
    if not __debug__:
        raise RuntimeError("Run without Python -O to retain the evidence checks")
    evidence = verify()
    if args.archives:
        distribution(args.archives, *evidence)
