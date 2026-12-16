"""Read rank tables and coordinates independently of the Rust writers."""
import csv
import subprocess
import sys
from collections import Counter
from pathlib import Path


def counts(path):
    with path.open() as stream:
        head, *rows = csv.reader(stream)
    assert rows and all(len(row) == len(head) for row in rows), path
    return head, [row[0] for row in rows], [list(map(int, row[1:])) for row in rows]


def hist(path):
    times, frames = [], []
    for line in path.read_text().splitlines():
        if line.startswith("Time (s): "):
            times.append(line.split()[-1])
            frames.append(Counter())
        else:
            count, composition = line.split(maxsplit=1)
            frames[-1][composition.strip()] += int(count)
    return times, frames


def coordinates(path):
    records = []
    centers = set()
    lengths = []
    for line in path.read_text().splitlines():
        if line.startswith("_cell.length_"):
            lengths.append(float(line.split()[1]))
        if not line.startswith("ATOM "):
            continue
        row = line.split()
        assert len(row) == 12 and int(row[1]) == len(records) + 1
        key = int(row[5])
        if row[3] == "COM":
            assert key not in centers, (path, key)
            centers.add(key)
        assert key in centers
        records.append((key, row[3], row[4], *map(float, row[7:10])))
    assert len(lengths) == 3
    return lengths, centers, records


def compare(root, serial, ranks, reader=None):
    for file in serial.rglob("*"):
        if file.is_file():
            assert file.read_bytes() == (root / file.relative_to(serial)).read_bytes(), file
    for key in ["copy_numbers_time", "histogram_complexes_time"]:
        file = key + ".dat"
        assert (serial / file).read_bytes() == (root / "mergeOUT" / file).read_bytes()
    header, times, rows = counts(serial / "copy_numbers_time.dat")
    ht, histograms = hist(serial / "histogram_complexes_time.dat")
    assert times == ht
    summed = [[0] * len(row) for row in rows]
    combined = [Counter() for _ in times]
    for rank in range(ranks):
        folder = root / "DATA"
        h, t, part = counts(folder / f"copy_numbers_time_{rank}.dat")
        assert h == header and t == times
        for dest, row in zip(summed, part):
            for i, value in enumerate(row):
                assert value >= 0
                dest[i] += value
        t, part = hist(folder / f"histogram_complexes_time_{rank}.dat")
        assert t == times
        for dest, row in zip(combined, part):
            dest.update(row)
    assert summed == rows and combined == histograms, root
    frames = sorted({int(f.stem.split("_")[1]) for f in (root / "PDB").glob("*.cif")})
    assert frames
    for frame in frames:
        ids, atoms = set(), []
        for rank in range(ranks):
            size, current, records = coordinates(root / "PDB" / f"{rank}_{frame}.cif")
            assert ids.isdisjoint(current)
            ids.update(current)
            atoms.extend(records)
        if reader is not None:
            merged = root.parent / "merged"
            merged.mkdir(exist_ok=True)
            output = merged / f"0_{frame}.cif"
            with output.open("xb") as stream:
                subprocess.run([reader, "merge-cif", "--ranks", str(ranks), "--step",
                                str(frame), root / "PDB"], stdout=stream, check=True)
            assert coordinates(output) == (size, ids, atoms), (root, frame)
        if frame in (frames[0], frames[-1]):
            name = "initial_crds.xyz" if frame == frames[0] else "final_coords.xyz"
            xyz = (serial / name).read_text().splitlines()
            assert len(atoms) == int(xyz[0]) == len(xyz) - 2
            for k in range(3):
                actual = sorted(row[3 + k] for row in atoms)
                expected = sorted(float(line.split()[k+1]) + size[k]/2 for line in xyz[2:])
                assert all(abs(a-b) <= 0.000501 for a, b in zip(actual, expected)), (root, frame)
    print("rank output", root.parent.name, len(frames), "frames")


if __name__ == "__main__":
    compare(Path(sys.argv[1]), Path(sys.argv[2]), int(sys.argv[3]), *sys.argv[4:])
