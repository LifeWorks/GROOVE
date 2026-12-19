"""PBS driver for the fixed five-type and six-site controls, with one worker per case."""
from concurrent.futures import ThreadPoolExecutor
from decimal import Decimal
from pathlib import Path
import shutil
import subprocess
import sys
import traceback

from compare_network_xyz import positions

TABLES = ("copy_numbers_time.dat", "bound_pair_time.dat", "event_counters_time.dat",
          "observables_time.dat", "transition_matrix_time.dat")


# Observed six-place crossings from 315277, keyed by absolute step,
# zero-based coordinate row and one-based axis. Direct imports and
# stock conversions have no exceptions.
ALLOWED = {
    "bridge_join-1-generated": {(4, 8, 1)},
    "indirect_join-fresh": {(7, 2, 2), (10, 5, 3)},
    "indirect_join-1-generated": {(9, 3, 3)},
    "leg1held-fresh": {(7, 21, 2)},
    "leg1held-5-generated": {(7, 17, 1), (9, 17, 1)},
    "leg3held-fresh": {(2, 21, 2), (5, 16, 2), (9, 17, 1), (9, 20, 1),
                       (9, 20, 2), (10, 21, 2)},
    "leg3held-1-generated": {(2, 21, 2), (3, 16, 1), (5, 16, 1),
                             (5, 16, 2), (8, 15, 2), (8, 22, 2)},
    "leg3held-2-generated": {(5, 19, 2), (9, 17, 1), (9, 20, 2)},
    "release-2-generated": {(s, r, 2) for s in (5, 6) for r in (3, 4)},
    "leg3break-fresh": {(s, 21, 2) for s in range(2, 11)},
}
for start_step in (1, 2, 5):
    ALLOWED[f"leg3break-{start_step}-generated"] = {
        (s, 21, 2) for s in range(start_step + 1, 11)
    }


def require(ok, context):
    if not ok:
        raise ValueError(context)


def same(a, b):
    require(a.read_bytes() == b.read_bytes(), (a, b))


def transition_state(path):
    # One active template, last in the file. Compare every lifetime
    # and matrix row, ignoring leading and trailing spaces only.
    rows = path.read_bytes().split(b"#Reactions", 1)[0].splitlines()[-1002:]
    require(len(rows) == 1002 and not rows[500].strip() and not rows[-1].strip(), path)
    return [row.strip() for row in rows]


def compare_xyz(ref, got, filename, start, sample, differences):
    a, b = [(p / filename).read_bytes().splitlines(keepends=True) for p in (ref, got)]
    size = int(a[0]) + 2
    if filename == "trajectory.xyz":
        require(len(a) == 12 * size and a[-size:] == a[-2*size:-size], ref)
        a = a[start*size:-size]
    require(len(a) == len(b) and len(a) % size == 0, sample)
    if a == b:
        return
    for i, (left, right) in enumerate(zip(a, b)):
        if left == right:
            continue
        row = i % size - 2
        x, y = left.split(), right.split()
        require(row >= 0 and len(x) == len(y) == 4 and x[0] == y[0] and x != y, (left, right))
        step = int(a[i-row-1].split()[1]) if filename.endswith("trajectory.xyz") else 10
        coords = [positions(p, step) for p in (ref, got)]
        require(all(len(points) == size - 2 for points in coords), sample)
        for col in range(1, 4):
            if x[col] == y[col]:
                continue
            p, q = [Decimal(points[row][col-1].decode()) for points in coords]
            print(sample, filename, i+1, step, row, col, p, q, sep="\t", file=differences)
            require((step, row, col) in ALLOWED.get(sample, ()) and
                    abs(p-q) <= Decimal("7e-8") and
                    [f"{v:.6f}".encode() for v in (p, q)] == [x[col], y[col]],
                    (sample, step, row, col, p, q))


def check_tables(src, got, start):
    for file in TABLES:
        data = (src / file).read_bytes()
        actual = (got / file).read_bytes()
        if file == "transition_matrix_time.dat":
            # The full schedule writes at zero and shutdown. A resumed
            # segment also prints its initial state.
            if start:
                data, actual = [v[v.rindex(b"time: "):] for v in (data, actual)]
        elif file == "observables_time.dat" and not data:
            require(not actual, (got, file))
            continue
        elif file == "event_counters_time.dat":
            data = b"".join(b"time " + r for r in data.split(b"time ")[start+1:12])
        else:
            rows = data.splitlines(keepends=True)
            skip = int(file == "observables_time.dat")
            data = rows[0] + b"".join(rows[max(1, start+1-skip):12-skip])
        require(data == actual, (got, file))


def check_case(run, cpp, name):
    src = run / "source" / name
    dest = run / name
    dest.mkdir()
    seed = next((name[len(p):] for p in ("seed", "surface") if name.startswith(p)), "123")
    serial = run / "cargo/release/nerdss-rs"
    fresh = dest / "fresh"
    result, paired = [], []
    with (dest / "case.log").open("w") as log, (dest / "differences").open("w") as diffs:
        def rust(path, *args):
            subprocess.run([serial, "-f", "cpp.inp", "--serial-neighbors", "--export-cpp",
                            "--out", path, *args], cwd=src, stdout=log, stderr=log,
                           check=True, timeout=120)

        def check_rust(path, step, label):
            check_tables(src, path, step)
            for n in range(step+1, 11):
                file = f"RESTARTS/rng_state{n}"
                same(src / file, path / file)
            same(src / "RESTARTS/rng_state10", path / "rng_state")
            for file in ("trajectory.xyz", "final_coords.xyz"):
                compare_xyz(src, path, file, step, label, diffs)

        def stock(directory, step, text, rng):
            original = directory / "original"
            for mode, pair in (("original", (src / text, src / rng)),
                               ("exported", (directory / "save/restart.dat", directory / "save/rng_state")),
                               ("generated", (fresh / text, fresh / rng))):
                path = directory / mode
                path.mkdir()
                shutil.copyfile(pair[0], path / "restart.dat")
                shutil.copyfile(pair[1], path / "rng_state")
                with (path / "cpp.log").open("w") as output:
                    subprocess.run([cpp, "-r", "restart.dat", "-s", seed], cwd=path,
                                   stdout=output, stderr=output, check=True, timeout=90)
                require(b"End simulation" in (path / "cpp.log").read_bytes().splitlines(), path)
                # The C++ fresh branch creates a zero-byte observables
                # file without labels. The restart branch omits it.
                no_labels = (src / "observables_time.dat").stat().st_size == 0
                if no_labels:
                    require(not (path / "DATA/observables_time.dat").exists(), path)
                if mode == "original":
                    continue
                for file in (*TABLES, "rng_state"):
                    if file == "observables_time.dat" and no_labels:
                        continue
                    same(original / "DATA" / file, path / "DATA" / file)
                for n in range(step+1, 11):
                    file = f"RESTARTS/rng_state{n}"
                    same(original / file, path / file)
                for file in ("DATA/trajectory.xyz", "DATA/final_coords.xyz"):
                    compare_xyz(original, path, file, step, f"{name}-{step}-{mode}", diffs)
            match = (original / "DATA/rng_state").read_bytes() == (src / "RESTARTS/rng_state10").read_bytes()
            paired.append((name, step, int(match)))

        def trial(step):
            path = dest / str(step)
            path.mkdir()
            text = f"RESTARTS/restart{step}.dat"
            rng = f"RESTARTS/rng_state{step}"
            if step == 1:
                coords = ["-c", "start.txt"] if (src / "start.txt").exists() else []
                rust(fresh, "-s", seed, *coords)
                check_rust(fresh, 0, f"{name}-fresh")
            expected = transition_state(src / text)
            require(transition_state(fresh / text) == expected, (name, step, "fresh matrix"))
            save = path / "save"
            args = ["--import-cpp", text, "--cpp-rng", rng]
            rust(save, *args, "--until", str(step))
            same(src / rng, save / "rng_state")
            require(transition_state(save / "restart.dat") == expected, (name, step, "saved matrix"))
            direct = path / "direct"
            rust(direct, *args)
            check_rust(direct, step, f"{name}-{step}-direct")
            rust(path / "native", "-r", save / "restart.rsdat")
            same(direct / "restart.rsdat", path / "native/restart.rsdat")
            rust(path / "round", "--import-cpp", save / "restart.dat", "--cpp-rng", save / "rng_state")
            for mode in ("native", "round"):
                for file in ("trajectory.xyz", "final_coords.xyz", "rng_state", *TABLES):
                    same(direct / file, path / mode / file)
                for n in range(step+1, 11):
                    file = f"RESTARTS/rng_state{n}"
                    same(direct / file, path / mode / file)
            if step in (1, 2, 5):
                stock(path, step, text, rng)

        for step in range(1, 11):
            try:
                trial(step)
                status = 0
            except Exception as error:
                print("failed", name, step, error)
                traceback.print_exc(file=log)
                status = 1
            result.append((name, step, status))
    print("checked", name)
    return result, paired, (dest / "differences").read_text()


def main(run, cpp, expected=35):
    names = sorted(p.name for p in (run / "source").iterdir() if (p / "cpp.inp").is_file())
    require(expected in (19, 35) and len(names) == expected, names)
    with ThreadPoolExecutor(max_workers=7) as pool:
        rows = list(pool.map(lambda m: check_case(run, cpp, m), names))
    with (run / "results.tsv").open("w") as out, (run / "paired").open("w") as pairs:
        print("case\tstep\texit", file=out)
        for trials, stock, _ in rows:
            for entry in trials:
                print(*entry, sep="\t", file=out)
            for entry in stock:
                print(*entry, sep="\t", file=pairs)
    (run / "differences").write_text("".join(d for _, _, d in rows))
    failures = sum(code for group, _, _ in rows for _, _, code in group)
    count = sum(len(pairs) for _, pairs, _ in rows)
    print(f"imports={expected*10} failures={failures} paired={count}")
    require(failures == 0 and count == 3 * expected, "incomplete serial validation")


if __name__ == "__main__":
    main(Path(sys.argv[1]), Path(sys.argv[2]), *map(int, sys.argv[3:]))
