"""Check the distribution records and, if supplied, the matching archives."""
import argparse
import csv
from hashlib import sha256
from pathlib import Path
import re
import tarfile

here = Path(__file__).resolve().parent
revision = "eccdb633ed0b7a7b124c8da425595e59d02984ee"
binary = "nerdss-rs-" + revision[:12] + "-x86_64-unknown-linux-gnu"
archives = {
    "376270": binary + ".tar.gz",
    "376271": binary + "-mpi.tar.gz",
    "376272": "nerdss-parallel-" + revision[:12] + ".tar.gz",
}


def rows(name, delimiter="\t"):
    with (here / name).open() as f:
        return list(csv.DictReader(f, delimiter=delimiter))


def evidence():
    for line in (here / "logs.sha256").read_text().splitlines():
        digest, name = line.split("  ", 1)
        assert sha256((here / name).read_bytes()).hexdigest() == digest, name
    queue = {r["job"]: r for r in rows("queue.tsv")}
    jobs = rows("receipts.tsv")
    assert len(jobs) == 5 and {r["job"] for r in jobs} == set(queue) == set(archives) | {"376268", "376273"}
    sums = (here / "SHA256SUMS").read_text().splitlines()
    assert len(sums) == len(archives)
    expected = {}
    for line in sums:
        digest, name = line.split("  ", 1)
        assert re.fullmatch("[a-f0-9]{64}", digest)
        expected[name] = digest
    assert set(expected) == set(archives.values())
    for job in jobs:
        number = job["job"]
        assert queue[number]["variables"].split(",")[0] == "REVISION=" + revision
        assert (job["state"], job["exit"], job["queue"]) == ("F", "0", queue[number]["queue"])
        log = (here / (number + ".log.txt")).read_text()
        assert revision in log and log.rstrip().endswith("exit=0")
        if number in archives:
            name = archives[number]
            assert expected[name] + "  " + name in log.splitlines()
        if number == "376271":
            assert "/plane-mpi\n" in log and "/resumed-mpi\n" in log
        if number == "376272":
            for mode in ("serial", "threaded", "mpi", "hybrid"):
                assert f"376272.bcm11/{mode}\n" in log
        if number == "376273":
            for ranks in (1, 4):
                assert f"contract passed ranks={ranks} rounds=6 profiled_rounds=6" in log
            for mode in ("serial", "nerdss-rs-rsmpi", "nerdss-rs-rsmpi-hybrid"):
                assert f"376273.bcm11/{mode}\n" in log
        if number == "376268":
            files = re.findall(r"^([0-9a-f]{64})  .*/(continuous|second)/restart.rsdat$", log, re.M)
            assert len(files) == 2 and files[0][0] == files[1][0]
            assert {s for _, s in files} == {"continuous", "second"}
            assert "Clean checkout, installed simulation, split restart and analysis passed" in log
    results = re.findall(r"^test result: ok. (\d+) passed; (\d+) failed; (\d+) ignored;",
                         (here / "tests.log.txt").read_text(), re.M)
    assert [sum(map(int, col)) for col in zip(*results)] == [1046, 0, 63]
    counts = rows("counts.csv", ",")
    assert [float(r["Time (s)"]) for r in counts] == [0, 1.7e-6, 3.9e-6]
    assert all(int(r["A(ser~U)"]) + int(r["A(ser~P)"]) == 108 for r in counts)
    print("5 successful PBS jobs, 1,046 passes, 63 ignored, identical step 39 restarts and 3 archive digests")
    return expected


def verify_files(folder, expected):
    assert (folder / "SHA256SUMS").read_bytes() == (here / "SHA256SUMS").read_bytes()
    tested = (here.parent / "9adw/376267.binaries.sha256").read_text().splitlines()
    serial, = [line.split()[0] for line in tested if line.endswith("/nerdss-rs")]
    assert serial+"  " in (here / "376268.log.txt").read_text()
    for name, digest in expected.items():
        file = folder / name
        assert sha256(file.read_bytes()).hexdigest() == digest, name
        root = name[:-len(".tar.gz")] + "/"
        with tarfile.open(file, "r:gz") as archive:
            files = {p.name[len(root):] for p in archive if p.isfile() and p.name.startswith(root)}
            assert {"LICENSE", "SHA256SUMS"} <= files
            prefix = "" if name == archives["376272"] else "src/"
            manifest = archive.extractfile(root + prefix + "rust/Cargo.toml").read().decode()
            assert 'version = "0.2.0"' in manifest.splitlines()
            if name == archives["376272"]:
                assert {"REBUILD.md", ".cargo/config.toml", "rust/rayon/Cargo.toml",
                        "rust/mpi/Cargo.toml", "rust/hybrid/Cargo.toml"} <= files
                assert archive.extractfile(root + "REVISION").read().decode().strip() == revision
            else:
                assert {"README.txt", "example/short.inp", "src/rust/Cargo.toml"} <= files
                info = archive.extractfile(root + "BUILD.txt").read().decode()
                assert info.splitlines()[0] == "Source revision " + revision
                executable = archive.extractfile(root + "bin/nerdss-rs").read()
                assert sha256(executable).hexdigest() == serial
                bins = {"bin/nerdss-data", "bin/nerdss-rs"}
                if name == archives["376271"]:
                    bins.add("bin/nerdss-rs-mpi")
                    assert "Open MPI 4.1.8" in info
                assert {s for s in files if s.startswith("bin/")} == bins
        print("Verified", name)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archives", type=Path, help="directory with all three archives and SHA256SUMS")
    args = parser.parse_args()
    expected = evidence()
    if args.archives:
        verify_files(args.archives, expected)
