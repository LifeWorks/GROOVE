"""Directional mobility, live XYZ width, original imports and generator state."""
import csv
from pathlib import Path
from zipfile import ZipFile
from transfer_site import root, run, rust


def series(path, first):
    with (path / "copy_numbers_time.dat").open() as f:
        header, *rows = csv.reader(f)
    assert header[1:] == ["A(x)", "B(z)", "B(y)"], header
    assert len(rows) == 11-first or (len(rows) == 12-first and rows[-1] == rows[-2])
    lines = (path / "trajectory.xyz").read_text().splitlines()
    offset = 0
    frames = []
    for step, row in enumerate(rows[:11-first], first):
        a, b, second = map(int, row[1:])
        assert b == second and a+b == 2
        assert abs(float(row[0])-step*1e-7) < 1e-17
        n = 2*a+3*b
        assert lines[offset:offset+2] == [str(n), f"iteration: {step}"]
        pose = [line.split() for line in lines[offset+2:offset+2+n]]
        assert len(pose) == n
        labels = "".join(p[0] for p in pose)
        assert labels.count("A") == 2*a and labels.count("B") == 3*b
        offset += n+2
        frames.append((a, b, labels, pose))
    return frames


with ZipFile("rust/reports/9yq/reference.zip") as data:
    data.extractall(root)
d = root / "asymmetric"
base = series(d / "DATA", 0)
failed = False
with (root / "direction.tsv").open("w", buffering=1) as out:
    table = csv.writer(out, delimiter="\t", lineterminator="\n")
    table.writerow("source exit step cppA cppB A B original labels pose_match rng_match".split())
    for first, tag, args in [
        (0, "fresh", ["-f", "model.inp", "-s", "123", "-c", "initial.txt"]),
        (1, "paired", ["-f", "model.inp", "--import-cpp"]),
        (2, "standalone", ["-r"]),
    ]:
        if first:
            args += [f"RESTARTS/restart{first}.dat", "--cpp-rng", f"RESTARTS/rng_state{first}"]
        status = run(d, tag, [rust, *args, "--until", "10", "--out", tag, "--export-cpp"])
        print(tag, status)
        if status:
            print((d / f"{tag}.log").read_text()[-900:])
            table.writerow([tag,status,first]+["-"]*8)
            failed = True
            continue
        for step, (a,b,labels,pose) in enumerate(series(d/tag,first), first):
            old_a,old_b,old_labels,original = base[step]
            rng = "-"
            if step > first:
                p = Path("RESTARTS") / f"rng_state{step}"
                rng = int((d/tag/p).read_bytes()[:4996] == (d/p).read_bytes()[:4996])
            table.writerow([tag,status,step,old_a,old_b,a,b,old_labels,labels,
                            int(pose == original),rng])
            if (a,b,labels,pose) != base[step] or rng == 0:
                failed = True
                if pose != original:
                    print(tag, step, next((p for p in zip(pose, original) if p[0] != p[1]), None))
assert not failed
