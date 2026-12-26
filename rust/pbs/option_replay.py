"""Audit full time grids, original automatic periods and real restart suffixes."""
import csv
import os
from pathlib import Path
import re

from transfer_site import root, run, cpp, rust
from input_options import digest, exercise, keys, files


def exact(a, b):
    assert a.is_file() and b.is_file() and digest(a) == digest(b), (a, b)


def period(path):
    rows = dict(re.findall(r"^(\w+) = (.*)$", path.read_text()[:2400], re.M))
    return tuple(rows[k] for k in keys[:5])


def compare(a, b, name):
    # The C++ shutdown write can repeat the entire final frame. Never
    # trim a frame without proving it is an identical complete record.
    stock, candidate = (a / name).read_bytes(), (b / name).read_bytes()
    if stock == candidate:
        return "identical"
    if name == "trajectory.xyz":
        last = len(candidate.rstrip().splitlines()) - int(candidate.splitlines()[0]) - 2
        frame = b"".join(candidate.splitlines(keepends=True)[last:])
    elif name == "transition_matrix_time.dat":
        frame = candidate[candidate.rindex(b"\ntime: ") + 1:]
    else:
        frame = candidate.splitlines(keepends=True)[-1]
    assert frame and stock == candidate + frame, (a, b, name)
    return "identical+repeat"


def inputs(writer):
    with (root / "options.tsv").open("w") as out:
        table = csv.writer(out, delimiter="\t", lineterminator="\n")
        table.writerow(["case", "solver", "exit", *keys, *files])
        for name in ("defaults", "aligned", "sphere", "transit", "metadata", "pair", "free", "overlap"):
            exercise(name, table)
            old = os.environ["ALIGNED_JOB" if name == "aligned" else "ORIGINAL_JOB"]
            base = root.parent / f"{old}.bcm11" / name
            d = root / name
            ref, rs = base / "DATA", d / "rs"
            exact(ref / "initial_crds.xyz", rs / "initial_crds.xyz")
            if name == "sphere":
                # Stock reached only the initial frame. Check the saved
                # radius and replay the equivalent explicit Rust spelling.
                model = (d / "model.inp").read_text()
                (d / "explicit.inp").write_text(model.replace("sphereR", "isSphere = true\n    sphereR"))
                assert run(d, "explicit", [rust, "-f", "explicit.inp", "-s", "123", "--out", "explicit", "--export-cpp"]) == 0
                ref = d / "explicit"
                geometry = next(r for r in (rs / "restart.dat").read_text().splitlines()
                                if r.startswith("implicitLipidsParams = ")).split()
                assert geometry[5] == "1" and float(geometry[6]) == 25
                archives = ref / "RESTARTS"
            else:
                assert int((base / "cpp.exit").read_text()) == 0
                archives = base / "RESTARTS"
            periods = period(ref / "restart.dat")
            assert periods == period(rs / "restart.dat")
            cuts = {p.name for p in archives.glob("restart*.dat")}
            assert cuts and cuts == {p.name for p in (rs / "RESTARTS").glob("restart*.dat")}
            for cut in cuts:
                assert period(archives / cut) == period(rs / "RESTARTS" / cut) == periods
                key = cut.replace("restart", "rng_state").removesuffix(".dat")
                if (archives / key).exists():
                    exact(archives / key, rs / "RESTARTS" / key)
            for f in ("final_coords.xyz", "rng_state"):
                exact(ref / f, rs / f)
            results = [compare(ref, rs, f) for f in files]
            row = [name, "stock-initial+explicit-Rust" if name == "sphere" else "stock", ",".join(periods),
                   len(cuts), "identical", "identical", *results]
            writer.writerow(row)
            print(*row)


def joins(writer):
    for name in ("plain", "partner", "system", "motion"):
        ref = root.parent / (os.environ["LIMITS_JOB"] + ".bcm11") / name
        direct = root.parent / (os.environ["REPLAY_JOB"] + ".bcm11") / name
        exact(cpp, ref.parent / "cpp")
        d = root / ("join_" + name)
        d.mkdir()
        for f in ("model.inp", "contact.txt", "A.mol", "R.mol"):
            exact(ref / f, direct / f)
            (d / f).write_bytes((ref / f).read_bytes())
        for f in ("final_coords.xyz", "rng_state"):
            exact(ref / "DATA" / f, direct / "rs" / f)
        results = [compare(ref / "DATA", direct / "rs", f) for f in files]
        row = [name, "stock-joins", "-", 10, "identical", "identical", *results]
        writer.writerow(row)
        print(*row)
        for source, archive in (("original", ref), ("export", direct / "rs")):
            first = archive / "RESTARTS/restart1.dat"
            stream = archive / "RESTARTS/rng_state1"
            if not stream.is_file():
                stream = archive / "RESTARTS/rng_state1.dat"
            status = run(d, source, [rust, "-f", "model.inp", "--import-cpp", first, "--cpp-rng", stream,
                                     "--out", source, "--export-cpp"])
            if status:
                print((d / (source + ".log")).read_text()[-300:])
            assert status == 0
            for f in ("final_coords.xyz", "rng_state"):
                exact(ref / "DATA" / f, d / source / f)
            for step in range(2, 11):
                cut = f"RESTARTS/restart{step}.dat"
                rows = [(p / cut).read_text().split("#counterArrays.NLoops .nCancels")[1]
                        .strip().splitlines()[0].split() for p in (ref, d / source)]
                assert rows[0] == rows[1], (source, step, rows)
            row = [name, source + "-resume", "-", 9, "identical", "identical", "-", "-", "-"]
            print(*row)
            writer.writerow(row)


with (root / "checks.tsv").open("w") as output:
    writer = csv.writer(output, delimiter="\t", lineterminator="\n")
    writer.writerow(["case", "reference", "schedule", "archives", "final_xyz", "rng", *files])
    if os.environ.get("ONLY") != "joins":
        inputs(writer)
    if os.environ.get("ONLY") != "inputs":
        joins(writer)
