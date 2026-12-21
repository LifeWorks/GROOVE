"""Read title, atom and bond sections in order and compare to pre-#118 output."""
import csv
from pathlib import Path
import sys


def inspect(folder, baseline):
    data = (folder / "system.psf").read_bytes()
    before = (baseline / "system.psf").read_bytes()
    assert before.count(b"       2 !NTITLE\n") == 1
    assert data == before.replace(b"       2 !NTITLE\n", b"       3 !NTITLE\n")
    lines = iter(data.splitlines())
    assert next(lines) == b"PSF CMAP CHEQ" and next(lines) == b""
    count, key = next(lines).split()
    assert key == b"!NTITLE"
    title = [next(lines) for _ in range(int(count))]
    assert len(title) == 3 and all(row.startswith(b"REMARKS ") for row in title)
    molecules, complexes = [int(row.split()[-1]) for row in title[1:]]
    assert 0 <= complexes <= molecules
    assert next(lines) == b""
    count, key = next(lines).split()
    assert key == b"!NATOM"
    xyz = (folder / "initial_crds.xyz").read_bytes().splitlines()
    atoms = int(count)
    assert int(xyz[0]) == atoms == len(xyz) - 2
    group = -1
    for serial, coord in enumerate(xyz[2:], 1):
        atom, label, index, site, *_ = next(lines).split()
        assert int(atom) == serial and label == coord.split()[0][:3]
        if int(index) != group:
            assert int(index) == group + 1 and site == b"COM"
            group += 1
    assert group + 1 == molecules
    count, key, _ = next(line for line in lines if line.strip()).split()
    assert key == b"!NBOND:"
    bonds = int(count)
    endpoints = [int(item) for line in lines for item in line.split()]
    assert len(endpoints) == 2 * bonds
    assert all(1 <= item <= atoms for item in endpoints)
    assert all(a != b for a, b in zip(endpoints[::2], endpoints[1::2]))
    return molecules, complexes, atoms, bonds


def runs(job):
    with (job / "results.tsv").open() as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    assert len(rows) == len({(r["input"], r["seed"]) for r in rows}) == 92
    assert all(r["exit"] == "0" for r in rows)
    return [(r["input"], r["seed"], r["sha256"]) for r in rows]


def main(current, previous):
    results = runs(current)
    assert results == runs(previous)
    writer = csv.writer(sys.stdout, delimiter="\t", lineterminator="\n")
    writer.writerow(["input", "seed", "segment", "molecules", "complexes", "atoms", "bonds"])
    for i, (name, seed, _) in enumerate(results):
        base = Path("seed-" + seed) / str(i % 23 + 1)
        for segment in ("full", "first", "last", "readback"):
            path = base / segment
            info = inspect(current / path, previous / path)
            writer.writerow([name, seed, segment, *info])


if __name__ == "__main__":
    main(Path(sys.argv[1]), Path(sys.argv[2]))
