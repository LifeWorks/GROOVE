"""Reopen both catalytic edits, all native cuts, and every reference return."""
import csv
from hashlib import sha256
from io import StringIO
from pathlib import Path
import sys

here = Path(__file__).resolve().parent
solver = "8403bb8883b5332d994b10cc52a924bfeda33fa4"
first = "79f6f51767a65d32dec0fa6fe326fde093ab483b"
fixed = "dc38f99d1b506767a4d8da2a1eafa2c0f976b133"
jobs = {"point": 318893, "trailing": 318895, "leading": 318896}


def read(path, sep="\t"):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter=sep))


def data(folder, name):
    return (folder/name).read_bytes()


def summary(path):
    frames = []
    for label in ("held", "full"):
        with (path/label/"copy_numbers_time.dat").open() as f:
            _, *rows = csv.reader(f)
        if label == "held":
            assert len(rows) == 3 and rows[0][1:] == rows[1][1:] == rows[2][1:]
            frames.append(rows[0])
            prior = rows[-1]
        else:
            assert len(rows)==8 and prior == rows[0]
            frames.extend(rows)
    return "/".join(",".join(r[1:]) for r in frames)


def compare(path, row):
    assert row["counts"] == summary(path)
    names = ["trajectory.xyz", "final_coords.xyz", "copy_numbers_time.dat", "rng_state"]
    if row["group"] != "point":
        names.append("observables_time.dat")
        site = row["variant"][0]
        pair = "qc" if row["variant"].endswith("r") else "cq"
        product = ".".join(f"A({s}~U!1)" for s in pair)
        for label in ("held", "full"):
            changes = read(path/label/"observables_time.dat", ",")
            counts = read(path/label/"copy_numbers_time.dat", ",")
            assert len(changes) == len(counts)
            for r, c in zip(changes, counts):
                assert r["Time (s)"] == c["Time (s)"]
                active = int(c[f"A({site}~P)"])
                bonds = int(c[product])
                if row["group"] == "leading":
                    assert int(r["changed"]) == active+bonds
                else:
                    assert (int(r["changed"]), int(r["bound"])) == (active, bonds)
    for ref, other in (("held","earlier"), ("full","from_held"), ("full","from_cut"), ("tail","from_tail")):
        assert all(data(path/ref, name) == data(path/other, name) for name in names)
    for label in ("full", "tail", "staged"):
        assert sha256(data(path/label, "restart.rsdat")).hexdigest() == row["sha256"]
    expected = data(path/"full", "copy_numbers_time.dat").splitlines()
    actual = data(path/"back/DATA", "copy_numbers_time.dat").splitlines()
    if len(actual) == len(expected)+1 and actual[-1] == actual[-2]:
        actual.pop()
    assert actual == expected and len(expected)==9
    assert data(path/"full", "final_coords.xyz") == data(path/"back/DATA", "final_coords.xyz")
    rng = []
    for i in range(4, 11):
        word = data(path/"full", f"RESTARTS/rng_state{i}")[:4996]
        assert len(word) == 4996 and word == data(path/"back", f"RESTARTS/rng_state{i}")[:4996]
        rng.append(word)
    return [sha256(data(path/"cut", "restart.dat")).hexdigest(),
            sha256(data(path/"full", "final_coords.xyz")).hexdigest(),
            sha256(b"".join(rng)).hexdigest()]


def table(root):
    result = StringIO()
    out = csv.writer(result, delimiter="\t", lineterminator="\n")
    failed = (root/"318894.bcm11/job.log").read_text().splitlines()
    assert failed[:2] == ["Testing "+solver, "Driver "+first]
    assert failed[-2:] == ["AssertionError", "exit=1"]
    for group, job in jobs.items():
        folder = root/f"{job}.bcm11"
        log = (folder/"job.log").read_text().splitlines()
        assert log[:2] == ["Testing "+solver, "Driver "+(fixed if group=="leading" else first)]
        assert log[-1] == "exit=0"
        rows = read(folder/"catalytic_rates.tsv")
        assert len(rows)==64
        if group == "point":
            out.writerow(["job", *rows[0], "cut_sha256", "xyz_sha256", "mt_sha256"])
        for row in rows:
            assert row["group"] == group
            name = "-".join(row[k] for k in ("variant","action","seed"))
            info = compare(folder/name, row)
            out.writerow([job, *row.values(), *info])
    return result.getvalue()


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 3:
        raise SystemExit("measure.py PBS_ROOT DESTINATION")
    (Path(sys.argv[2])/"rates.tsv").write_text(table(Path(sys.argv[1])))
