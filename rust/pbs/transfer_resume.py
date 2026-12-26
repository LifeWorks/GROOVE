"""Compare explicit transfer state counts against actual molecule identities."""
import csv
from pathlib import Path
from zipfile import ZipFile
from transfer_site import root, run, rust


def series(path, first):
    with (path / "copy_numbers_time.dat").open() as f:
        header, *rows = csv.reader(f)
    assert header[1:] == ["A(x~U)", "A(x~P)", "B(x~U)", "B(x~P)"]
    assert len(rows) >= 11 - first and (len(rows) == 11 - first or
            (len(rows) == 12 - first and rows[-1] == rows[-2]))
    lines = (path / "trajectory.xyz").read_text().splitlines()
    frames = []
    for j, row in enumerate(rows[:11 - first]):
        i = j + first
        assert abs(float(row[0]) - i * 1e-7) < 1e-17
        assert lines[j*6:j*6+2] == ["4", f"iteration: {i}"]
        poses = [line.split() for line in lines[j*6+2:j*6+6]]
        assert len(poses) == 4 and poses[0] == poses[1] and poses[2] == poses[3]
        kinds = "".join(p[0] for p in poses[::2])
        for kind, x, y, z in poses[::2]:
            r2 = sum(float(v)**2 for v in (x, y, z))
            assert (kind == "A" and r2 >= 24**2) or (kind == "B" and r2 <= 24**2)
        frames.append((kinds, tuple(map(int, row[1:])), poses))
    return frames


def check(table, name):
    d = root / name
    original = series(d / "DATA", 0)
    paths = [("fresh", 0, ["-f", "model.inp", "-s", "123", "-c", "initial.txt"])]
    if name == "matched":
        for cut, arg in [(1, ["-f", "model.inp", "--import-cpp"]), (2, ["-r"])]:
            paths.append((f"from{cut}", cut, [*arg, f"RESTARTS/restart{cut}.dat",
                                               "--cpp-rng", f"RESTARTS/rng_state{cut}"]))
    for tag, first, args in paths:
        status = run(d, tag, [rust, *args, "--until", "10", "--out", tag, "--export-cpp"])
        print(name, tag, status)
        if status:
            print((d / f"{tag}.log").read_text()[-500:])
        assert status == 0
        frames = series(d / tag, first)
        for i, (kinds, counts, poses) in enumerate(frames, first):
            orig_kinds, orig_counts, orig_poses = original[i]
            rng = "-"
            if name == "matched":
                expected = (0, kinds.count("A"), 0, kinds.count("B"))
                assert (orig_kinds, orig_poses) == (kinds, poses)
                if i > first:
                    stream = Path("RESTARTS") / f"rng_state{i}"
                    assert (d / tag / stream).read_bytes()[:4996] == (d / stream).read_bytes()[:4996]
                    rng = "match"
            else:
                expected = (1, 0, 1, 0)
                assert kinds == "AB"
            assert counts == expected, (tag, i, counts, expected)
            table.writerow([name, tag, i, orig_kinds, kinds, *orig_counts, *counts, rng])
        if tag != "fresh":
            for output in ("final_coords.xyz", "rng_state"):
                assert (d / "fresh" / output).read_bytes() == (d / tag / output).read_bytes()


if __name__ == "__main__":
    with ZipFile("rust/reports/9xy/reference.zip") as archive:
        archive.extractall(root)
    with (root / "restore.tsv").open("w", buffering=1) as out:
        table = csv.writer(out, delimiter="\t", lineterminator="\n")
        table.writerow("case source step cpp rs cpp_AU cpp_AP cpp_BU cpp_BP AU AP BU BP rng".split())
        for origin in ("matched", "unmatched"):
            check(table, origin)
