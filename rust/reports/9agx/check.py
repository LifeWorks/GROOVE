"""Check the pinned installation, replay, packaging and optional local archive set."""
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


def accounting():
    out = {}
    missing_inputs = None
    receipts = {r["job"]: r for r in records("receipts.tsv")}
    choices = records("scheduling/decisions.tsv")
    submitted = {r["job"]: r["qsub"] for r in records("scheduling/submissions.tsv")}
    for q in records("queue.tsv"):
        job, label = q["job"], q["test"]
        status = receipts.pop(job)
        assert status["state"] == "F" and status["queue"] == q["queue"]
        assert {r["queue"] for r in choices if r["job"] == job and r["selected"] == q["queue"]} == QUEUES
        assert submitted.pop(job).endswith("-v " + q["variables"] + " " + q["script"])
        log = (HERE / f"{job}.log.txt").read_text()
        assert log.splitlines()[-1] == "exit=" + status["exit"], job
        if job == "377266":
            assert status["exit"] == "2" and "pathspec 'rust/MPI_TUNING_GUIDE.md'" in log
            continue
        if job == "377314":
            # Keep the failed attempt. It produced no accepted distribution.
            assert label == "serial" and status["exit"] == "1"
            assert "PASS packaged 1.4 continuation from step 4" in log
            assert "377057.bcm11/cases/planar_rust_0/model.inp" in log
            assert "No such file or directory" in log and "PASS packaged planar" not in log
            missing_inputs = q["script"], q["variables"]
            continue
        assert status["exit"] == "0", job
        if label == "serial_replay":
            assert missing_inputs == (q["script"], q["variables"])
            label = "serial"
        if label == "tuning_export":
            assert "PASS both printed tuning layouts and Bash/Fish syntax" in log
            a, b = [[list(r.values())[3:] for r in records(f"{job}.events.tsv") if r["stack"] == stack]
                    for stack in ("4", "5")]
            assert a == b and len(a) == 33
            continue
        variables = dict(item.split("=", 1) for item in q["variables"].split(","))
        assert label not in out and variables["REVISION"] in log
        out[label] = job, variables, log
    assert missing_inputs and not receipts and not submitted
    return out


def installation(job, log):
    previous = HERE.parent / "9agq/377147.tests.log.txt"
    tests = HERE / f"{job}.tests.log.txt"
    old, new = Counter(results(previous)), Counter(results(tests))
    assert not old - new, old - new
    added = {k.split("::")[-1] for (_, k), status in (new - old) if status == "ok"}
    assert added == {"routed_pairs_use_post_release_occupancy_in_storage_order",
                     "count_payload_and_headers_separately_including_empty_ranks",
                     "indexed_free_contacts_match_full_search_then_filter"}, added
    totals = re.findall(r"^test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;",
                        tests.read_text(), re.M)
    assert [sum(map(int, col)) for col in zip(*totals)] == [1078, 0, 63]
    assert "Clean checkout, installed simulation, split restart and analysis passed" in log
    checkpoints = re.findall(r"^([a-f0-9]{64})  .*/(?:continuous|second)/restart.rsdat$", log, re.M)
    assert len(checkpoints) == 2 and len(set(checkpoints)) == 1
    assert (HERE / f"{job}.counts.csv").read_bytes() == (HERE.parent / "9agq/377147.counts.csv").read_bytes()
    tools = {name: digest for digest, name in re.findall(
        r"^([a-f0-9]{64})  .*/install/bin/(nerdss-\S+)$", log, re.M)}
    assert set(tools) == {"nerdss-rs", "nerdss-data"}
    return tools


def verify():
    for name, digest in hashes((HERE / "logs.sha256").read_text()).items():
        assert sha256((HERE / name).read_bytes()).hexdigest() == digest, name
    jobs = accounting()
    rev = jobs["serial"][1]["REVISION"]
    assert re.fullmatch("[0-9a-f]{40}", rev)
    prefix = f"nerdss-rs-{rev[:12]}-x86_64-unknown-linux-gnu"
    source = f"nerdss-parallel-{rev[:12]}.tar.gz"
    files = {"serial": prefix + ".tar.gz", "ompi4": prefix + "-ompi4.tar.gz",
             "ompi5": prefix + "-ompi5.tar.gz", "source4": source, "source5": source}
    assert set(jobs) == set(files) | {"install"} | {"deploy_" + key for key in RUNTIMES}
    assert all(v["REVISION"] == rev and "nerdss-rs v0.4.0" in log for _, v, log in jobs.values())
    tools = installation(jobs["install"][0], jobs["install"][2])
    archives = hashes((HERE / "SHA256SUMS").read_text())
    assert set(archives) == set(files.values())
    sizes = {r["job"]: r for r in records("archive-sizes.tsv")}
    assert sizes["377314"]["status"] == "not distributed"
    assert sizes["377314"]["sha256"] == archives[files["serial"]]
    for kind, name in files.items():
        job, variables, log = jobs[kind]
        assert archives[name] + "  " + name in log.splitlines()
        assert sizes[job]["file"] == name and sizes[job]["sha256"] == archives[name]
        assert sizes[job]["status"] == "v0.4.0 candidate"
        if kind.startswith("source"):
            version = RUNTIMES["ompi" + kind[-1]]
            assert "PASS offline serial, Rayon, MPI and hybrid directories with Open MPI " + version in log
            assert log.count("test result: ok.") == 2
            continue
        assert "PASS packaged 1.4 continuation from step 4" in log
        if kind == "serial":
            assert "Verified serial binaries without MPI" in log
            for model in ("planar", "sphere", "catalyst"):
                actual = hashes((HERE / f"{job}.{model}.sha256").read_text())
                expected = hashes((HERE.parent / f"9agq/377152.{model}.sha256").read_text())
                assert actual == expected and len(actual) == 14
                assert f"PASS packaged {model} 14 files from 9agj/377057" in log
        else:
            version = RUNTIMES[kind]
            assert f"Verified Open MPI {version} and bin/nerdss-rs-mpi" in log
            assert f"This package requires Open MPI {kind[-1]}." in log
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
        assert set(hashes((HERE / f"{job}.binaries.sha256").read_text())) == {
            "bin/nerdss-rs-rsmpi", "bin/nerdss-rs-rsmpi-hybrid"}
        assert "nerdss-rs-rsmpi-hybrid" in (HERE / f"{job}.resume.fish").read_text()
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
    print("PASS 1078 tests, installed restart, 42 reference files, two guides and three portable installations")
    return rev, tools, archives


def distribution(folder, rev, tools, digests):
    assert (folder / "SHA256SUMS").read_bytes() == (HERE / "SHA256SUMS").read_bytes()
    assert {p.name for p in folder.glob("*.tar.gz")} == set(digests)
    for name, expected in digests.items():
        path = folder / name
        assert sha256(path.read_bytes()).hexdigest() == expected
        sizes = [int(r["bytes"]) for r in records("archive-sizes.tsv") if r["file"] == name]
        assert sizes and set(sizes) == {path.stat().st_size}
        root = name[:-len(".tar.gz")] + "/"
        checksums, docs = {}, {}
        with tarfile.open(path, "r:gz") as archive:
            for member in archive:
                if not member.isfile():
                    continue
                assert member.name.startswith(root)
                key = member.name[len(root):]
                assert "./" + key not in checksums
                raw = archive.extractfile(member).read()
                checksums["./" + key] = sha256(raw).hexdigest()
                if not key.startswith("vendor/") and (key.endswith((".toml", ".txt")) or
                                                        key in ("SHA256SUMS", "REVISION", "OPENMPI_MAJOR")):
                    docs[key] = raw.decode()
        del checksums["./SHA256SUMS"]
        assert hashes(docs["SHA256SUMS"]) == checksums
        assert "./LICENSE" in checksums
        crates = ["rust", "rust/mpi"]
        prefix = ""
        if name.startswith("nerdss-parallel-"):
            assert docs["REVISION"].strip() == rev
            assert {"./REBUILD.md", "./.cargo/config.toml", "./rust/rsmpi/Cargo.lock"} <= checksums.keys()
            for pkg in ("mpi-0.8.2", "mpi-sys-0.2.4", "bindgen-0.72.1", "clang-sys-1.9.1"):
                assert f"./vendor/{pkg}/Cargo.toml" in checksums
            crates += ["rust/rayon", "rust/hybrid", "rust/rsmpi"]
        else:
            prefix = "src/"
            info = docs["BUILD.txt"]
            assert info.splitlines()[0] == "Source revision " + rev and "host: x86_64-unknown-linux-gnu" in info
            programs = {"./bin/" + tool for tool in tools}
            if "-ompi" not in name:
                assert "MPI runtime none" in info
            else:
                major = docs["OPENMPI_MAJOR"].strip()
                assert name.endswith("-ompi" + major + ".tar.gz")
                assert "Open MPI " + RUNTIMES["ompi" + major] in info
                assert f"requires Open MPI {major}" in docs["README.txt"]
                assert "./check-mpi.sh" in checksums
                programs.add("./bin/nerdss-rs-mpi")
            assert {key for key in checksums if key.startswith("./bin/")} == programs
            for tool, digest in tools.items():
                assert checksums["./bin/" + tool] == digest, (name, tool)
        for doc in ("mpi/openmpi.sh", "MPI_TUNING_GUIDE.md", "RSMPI_INSTALLATION.md", "releases/v0.4.0.md"):
            assert "./" + prefix + "rust/" + doc in checksums
        for crate in crates:
            assert 'version = "0.4.0"' in docs[prefix + crate + "/Cargo.toml"].splitlines()
        print(f"PASS {name} {path.stat().st_size} bytes {len(checksums)} regular files checked")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archives", type=Path)
    args = parser.parse_args()
    if not __debug__:
        raise RuntimeError("Run without Python -O to retain the evidence checks")
    evidence = verify()
    if args.archives:
        distribution(args.archives, *evidence)
