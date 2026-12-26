"""Check both side populations of the original compartment turnover inputs."""
import csv
from zipfile import ZipFile
from transfer_site import run, root, rust


def read(path):
    with (path / "copy_numbers_time.dat").open() as f:
        header, *rows = csv.reader(f)
    assert header[1:] == ["A(x)", "B(x)"] and len(rows) in (11, 12)
    if len(rows) == 12:
        assert rows.pop() == rows[-1]
    # The old XYZ count includes retired slots (#7). Step markers are
    # authoritative. Recount both sites of every live body independently.
    data = (path / "trajectory.xyz").read_text().splitlines()
    markers = [i for i, line in enumerate(data) if line.startswith("iteration: ")]
    assert len(markers) in (11, 12) and markers[0] == 1
    stops = [i-1 for i in markers[1:]] + [len(data)]
    frames = []
    assert len(markers) == len(stops)
    for frame, (start, end) in enumerate(zip(markers, stops)):
        t = min(frame, 10)
        clock, a, b = rows[t]
        assert abs(float(clock)-t*1e-7) < 1e-17
        count = int(data[start-1])
        assert data[start] == f"iteration: {t}"
        particles = [line.split() for line in data[start+1:end]]
        assert count == len(particles) or (path.name == "DATA" and count > len(particles))
        assert all(len(row) == 4 and row[0] in ("A", "B") for row in particles)
        assert len(particles) == (int(a)+int(b))*2
        assert particles[::2] == particles[1::2]
        bodies = sorted(particles[::2])
        assert sum(r[0] == "A" for r in bodies) == int(a)
        for kind, x, y, z in bodies:
            radius = sum(float(v)**2 for v in (x, y, z))
            assert (kind == "A" and radius >= 24**2) or (kind == "B" and radius <= 24**2)
        if frame > 10:
            assert bodies == frames[-1][1]
        else:
            frames.append(((int(a), int(b)), bodies, count))
    return frames


def replay(name, table):
    d = root / name
    status = run(d, "replay", [rust, "-f", "model.inp", "-c", "initial.txt", "-s", "123",
                                "--until", "10", "--out", "rs"])
    if status:
        print((d / "replay.log").read_text()[-500:])
    assert status == 0
    original = read(d / "DATA")
    current = read(d / "rs")
    assert len(original) == len(current) == 11
    for i, ((old, poses, printed), (counts, actual, live)) in enumerate(zip(original, current)):
        rng = f"RESTARTS/rng_state{i}"
        same = "-" if i == 0 else int((d / rng).read_bytes()[:4996] ==
                                      (d / "rs" / rng).read_bytes()[:4996])
        print(name, i, old, counts, int(poses == actual), same)
        table.writerow([name, i, *old, *counts, int(poses == actual), same, printed, len(poses)*2, live])
        if name == "target" and i:
            # Before movement the only two edits fill the A deficit
            # and trim the B excess. A crossing conserves the sum.
            a, b = current[i-1][0]
            assert sum(counts) == max(a, 1) + min(b, 1)


if __name__ == "__main__":
    with ZipFile("rust/reports/9yb/reference.zip") as archive:
        archive.extractall(root)
    with (root / "balance.tsv").open("w", buffering=1) as out:
        table = csv.writer(out, delimiter="\t", lineterminator="\n")
        table.writerow("case step cppA cppB A B same_poses same_rng cpp_header cpp_live rust_live".split())
        for case in ("rates", "target"):
            replay(case, table)
