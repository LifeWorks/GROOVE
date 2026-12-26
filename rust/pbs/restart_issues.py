"""Issue #4 and #9 confirmation using the current C++ reader and retained inputs."""
import csv
import hashlib
import re
import shutil
import subprocess
import sys
from pathlib import Path

RUN, PBS = map(Path, sys.argv[1:])
EXE = RUN / "source/bin/nerdss"
checks = []


def original(job, name):
    base = PBS / f"{job}.bcm11"
    assert (base / "job.log").read_text().strip().endswith("exit=0")
    return base / name


def execute(path, args, seed=123):
    with (path / "entry.log").open("wb") as log:
        subprocess.run([EXE, *args, "-s", str(seed)], cwd=path, stdout=log,
                       stderr=subprocess.STDOUT, check=True, timeout=90)
    assert b"End simulation" in (path / "entry.log").read_bytes(), path


def fresh(name, case, seed, old, new):
    path = RUN / name
    path.mkdir()
    raw = (case / "cpp.inp").read_text()
    assert raw.count(old) == 1
    (path / "model.inp").write_text(raw.replace(old, new))
    for template in case.glob("*.mol"):
        shutil.copyfile(template, path / template.name)
    execute(path, ["-f", "model.inp"], seed)
    return path


def resume(name, source, split):
    path = RUN / name
    path.mkdir()
    if split:
        for item, target in [("restart%d.dat", "restart.dat"), ("rng_state%d", "rng_state")]:
            shutil.copyfile(source / "RESTARTS" / (item % split), path / target)
    else:
        raw = (source / "DATA/restart.dat").read_bytes()
        assert b"currItr = 0\n" in raw and raw.count(b"numItr = 1\n") == 1
        (path / "restart.dat").write_bytes(raw.replace(b"numItr = 1\n", b"numItr = 11\n"))
        shutil.copyfile(source / "DATA/rng_state", path / "rng_state")
    execute(path, ["-r", "restart.dat"])
    return path


def frames(path):
    # Historical files include a duplicate last record and can carry stale
    # counts after deletion. Compare all actual ordered rows by iteration.
    data = (path / "DATA/trajectory.xyz").read_bytes().splitlines()
    markers = [k for k, row in enumerate(data) if row.startswith(b"iteration:")]
    result = {}
    for k, limit in zip(markers, markers[1:] + [len(data) + 1]):
        step = int(data[k].split()[-1])
        points = [tuple(row.split()) for row in data[k + 1:limit - 1]]
        assert all(len(p) == 4 for p in points)
        if step in result:
            assert result[step] == points
        result[step] = points
    return result


def tables(path, filename):
    rows = (path / "DATA" / filename).read_text().splitlines()
    pairs = filename.startswith("bound")
    sep = "\t" if pairs else ","
    # Only the pair counts describe current attachment. The remaining
    # columns are accumulated event counters, checked separately elsewhere.
    end = rows[0].split(sep).index("Nloops") if pairs else None
    table = {}
    for line in rows[1:]:
        fields = line.split(sep)
        value = tuple(fields[1:end])
        key = float(fields[0])
        assert key not in table or table[key] == value
        table[key] = value
    return [table[key] for key in sorted(table)]


def compare(name, ref, source, split, end, kind):
    dest = resume(name, source, split)
    left, right = frames(ref), frames(dest)
    assert set(right).issuperset(range(split + 1, end + 1)), name
    stream = hashlib.sha256()
    rng = xyz = counts = bonds = 0
    for step in range(split + 1, end + 1):
        filename = f"RESTARTS/rng_state{step}"
        a, b = [(p / filename).read_bytes() for p in (ref, dest)]
        assert len(a) > 0
        stream.update(b)
        rng += a == b
        xyz += left[step] == right[step]
    n = end - split
    totals = []
    for f in ("copy_numbers_time.dat", "bound_pair_time.dat"):
        a, b = (tables(p, f) for p in (ref, dest))
        assert len(a) == end + 1 and len(b) >= n, (name, f, len(a), len(b))
        totals.append(sum(x == y for x, y in zip(a[-n:], b[-n:])))
    counts, bonds = totals
    final = "DATA/final_coords.xyz"
    same = int((ref / final).read_bytes() == (dest / final).read_bytes())
    checks.append((kind, name, split, n, rng, xyz, counts, bonds, same, stream.hexdigest()))
    print(*checks[-1][:-1])
    return dest


def write(name, columns, rows):
    with (RUN / name).open("w") as stream:
        writer = csv.writer(stream, delimiter="\t", lineterminator="\n")
        writer.writerow(columns.split())
        writer.writerows(rows)


def check():
    short = ["free", "near", "contact", "cycle", "population"]
    rods = [f"{size}-{case}" for size in ("small", "large")
            for case in ("free", "near", "capture", "cycle", "population")]
    for geom, job, cases in (("box", 311620, short), ("sphere", 311622, short),
                             ("rod", 311667, rods)):
        for case in cases:
            src = original(job, case)
            for split in (1, 2, 5):
                compare(f"{geom}-{case}-{split}", src, src, split, 10, "carrier")
    assert len(checks) == 60 and sum(r[3] for r in checks) == 440

    seed_case = original(311620, "free")
    initial = fresh("initial", seed_case, 123, "nItr = 11", "nItr = 1")
    compare("step0", seed_case, initial, 0, 10, "initial")
    compare("again", seed_case, RUN / "box-free-1", 2, 10, "repeated")

    growth = original(312144, "cluster_growth")
    for split in (1, 2, 3):
        replay = compare(f"growth-{split}", growth, growth, split, 10, "source")
        if split == 2:
            xyz = b"193.40323936194181442261 444.16002137586474418640 11.76337618380784988403"
            for p in (growth, replay):
                assert xyz in (p / "RESTARTS/restart3.dat").read_bytes()
    # The original reuse control includes both deletion and replacement.
    # Vary the box aspect ratio as requested by #4, using two fixed seeds.
    reuse = original(311750, "reuse")
    births = []
    for seed in (17, 123):
        ref = fresh(f"reuse-{seed}", reuse, seed, "[1000,1000,1000]", "[1000,900,1100]")
        dest = compare(f"noncube-{seed}", ref, ref, 3, 7, "reuse")
        actual = frames(dest)
        # Phos is a single tagged spectator. Count A centers only.
        for step, rows in sorted(actual.items()):
            xs = [float(row[1]) for row in rows[::2] if row[0] == b"A"]
            assert min(xs) < 0 < max(xs) and all(-500 <= x <= 500 for x in xs)
            births.append((seed, step, len(xs), min(xs), max(xs), xs.count(0.)))
    write("reuse.tsv", "seed step live_a min_x max_x zero_x", births)
    assert all(r[4:8] == (r[3],)*4 and r[8] == 1 for r in checks), "check returns.tsv"


try:
    check()
finally:
    write("returns.tsv", "group case split steps rng xyz counts attachments final sha256_rng", checks)
