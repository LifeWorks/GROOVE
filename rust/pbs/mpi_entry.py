"""Check effective MPI paths, coordinate delivery and the two terminal 9ou origins."""
import csv
import os
from hashlib import sha256
from pathlib import Path
import shutil
import socket
import subprocess
import sys
from zipfile import ZipFile

root = Path(sys.argv[1])
archive = Path("rust/reports/9ou")
serial = root / "cargo/debug/nerdss-rs"
mpi = root / "cargo/debug/nerdss-rs-mpi"


def invoke(directory, tag, ranks, command, expected=0):
    prefix = []
    if ranks:
        prefix = ["mpiexec", "--host", socket.gethostname() + ":4", "--bind-to", "none",
                  "--mca", "pml", "ob1", "--mca", "btl", "self," + os.environ.get("GROOVE_OMPI_SHM", "vader"), "-np", str(ranks)]
    with (directory / (tag + ".log")).open("w") as log:
        result = subprocess.run([*prefix, *command], cwd=directory, stdout=log,
                                stderr=log, timeout=60)
    assert result.returncode == expected, (directory, tag, result.returncode)


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def table(path):
    with path.open() as source:
        return list(csv.reader(source))


def commands():
    invoke(root, "parser", 2, [root / "parse", "-r", "chosen.dat", "-c", "init.pdb"])
    with (root / "parser.tsv").open("w") as out:
        print("owner\tparameter_rank\trequested\tparsed\tcoordinates", file=out)
        for rank in (0, 1):
            owner, parameter, path, xyz = (root / f"parsed-{rank}.tsv").read_text().strip().split("\t")
            print(owner, parameter, "chosen.dat", path, xyz, sep="\t", file=out)
            assert (owner, parameter, path, xyz) == (str(rank), "0", "restart.dat0", "init.pdb")


def coords(out):
    original = []
    out.writerow("option x_nm cpp_initial_cif rust_initial_x rust_matches_serial stock_last rust_last".split())
    for index, (flag, x) in enumerate((("-c", -2), ("--coordinate", 2))):
        folder = root / f"center-{index}"
        folder.mkdir()
        for f in ["model.inp", "A.mol"]:
            shutil.copy(root / "stock" / f, folder / f)
        (folder / "init.pdb").write_text(f"ATOM      1 COM    A     1    {x:8.3f}{0:8.3f}{0:8.3f}\n")
        inputs = ["-f", "model.inp", "-s", "123", flag, "init.pdb"]
        invoke(folder, "original", 1, [root / "old-mpi", *inputs])
        original.append(digest(folder / "PDB/0_0.cif"))
        for ranks, binary, name in ((0, serial, "serial"), (2, mpi, "mpi")):
            invoke(folder, name, ranks, [binary, *inputs, "--mpi-inclusive", "--out", name])
        first = (folder / "mpi/trajectory.xyz").read_text().splitlines()[2].split()
        matched = all((folder / "serial" / f).read_bytes() == (folder / "mpi" / f).read_bytes()
                      for f in ["trajectory.xyz", "copy_numbers_time.dat", "restart.rsdat"])
        a = table(folder / "DATA/copy_numbers_time_0.dat")
        b = table(folder / "mpi/copy_numbers_time.dat")
        out.writerow([flag, x, original[-1], first[1], int(matched), a[-1][0], b[-1][0]])
        assert list(map(float, first[1:])) == [x, 0, 0] and matched
        assert len(a) == len(b) == 14 and float(a[-1][0]) == float(b[-1][0])
    assert original[0] == original[1]

def origins(mode, out):
    folder = root / mode
    ref = table(folder / "DATA/copy_numbers_time_0.dat")
    base = ["-f", "model.inp", "--mpi-inclusive", "--export-cpp"]
    files = ["copy_numbers_time.dat", "trajectory.xyz", "final_coords.xyz", "rng_state", "restart.rsdat"]
    for cut in (11, 12):
        incoming = ["--import-cpp", f"frame_{cut}.dat", "--cpp-rng", f"state_{cut}.gsl"]
        left, right, resumed = [f"{p}{cut}" for p in ["serial", "parallel", "resume"]]
        invoke(folder, left, 0, [serial, *base, *incoming, "--out", left])
        invoke(folder, right, 2, [mpi, *base, *incoming, "--rank-output", "--out", right])
        invoke(folder, resumed, 3, [mpi, *base, "-r", right + "/restart.rsdat",
                                    "--resident-motion", "--out", resumed])
        direct = table(folder / left / files[0])
        worker = table(folder / right / files[0])
        last = table(folder / resumed / files[0])
        state = (folder / right / "rng_state").read_bytes()[:4996]
        original = (folder / f"state_{cut}.gsl").read_bytes()[:4996]
        same = [int(digest(folder / left / f) == digest(folder / right / f)) for f in files]
        restored = all(digest(folder / resumed / f) == digest(folder / left / f) for f in files[2:])
        out.writerow([mode, cut, len(worker)-1, worker[1][0], worker[-1][0],
                      int(worker[1] == ref[cut+1]), int(state == original), *same, int(restored)])
        assert direct == worker and worker[1] == ref[cut+1]
        assert len(worker) == 14-cut and last == [worker[0], worker[-1]]
        assert worker[-1][0] == ref[-1][0] and (cut < 12 or state == original)
        assert all(same) and restored
        assert all(sum(map(int, row[1:])) == 108 for row in worker[1:])


if __name__ == "__main__":
    with ZipFile(archive / "rank_inputs.zip") as records:
        records.extractall(root)
    with (archive / "direct.tsv").open() as f:
        for row in csv.DictReader(f, delimiter="\t"):
            if row["step"] in ("11", "12"):
                for key, name in (("record", "frame_{}.dat"), ("generator", "state_{}.gsl")):
                    assert digest(root / row["mode"] / name.format(row["step"])) == row[key]
    commands()
    with (root / "coordinates.tsv").open("w") as f:
        coords(csv.writer(f, delimiter="\t", lineterminator="\n"))
    with (root / "endpoint.tsv").open("w") as f:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        out.writerow("mode cut rows start end origin unchanged_rng counts trajectory final rng native resume".split())
        for name in ("stock", "fast"):
            origins(name, out)
