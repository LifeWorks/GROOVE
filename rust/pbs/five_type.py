"""PBS driver for the five-type, six-site and multi-anchor controls, with one worker per case."""
from concurrent.futures import ThreadPoolExecutor
from decimal import Decimal
from pathlib import Path
import shutil
import subprocess
import sys
import traceback
from tempfile import TemporaryDirectory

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


def growth_frames(rows):
    frames = []
    i = 0
    while i < len(rows):
        units = int(rows[i])
        end = i + 2 + units
        require(0 < units and units % 8 == 0 and end <= len(rows)
                and rows[i+1].startswith(b"iteration: "), ("growth frame", i))
        frames.append(rows[i:end])
        i = end
    return frames


def growth_state(path):
    data = path.read_bytes()
    template, rest = data.split(b"#Reactions", 1)
    counts = template.split(b"#MolTemplates", 1)[1].splitlines()[1].split()
    n = int(counts[-1])
    require(counts == [b"2", b"1", str(n).encode()] and n > 0, path)
    require(b"numComplexs = 1" in template.splitlines()
            and f"numTotalUnits = {8*n}".encode() in template.splitlines(), path)
    pool = list(map(int, template.splitlines()[-1].split()))
    require(pool == [n, *range(1, n+1)], path)
    body = rest.split(b"#All Molecules and coordinates", 1)[1].splitlines()
    require(body[1].split() == [str(n+1).encode()]*2, path)
    slots = [row.split()[:4] for row in body if len(row.split()) == 5
             and row.split()[1:2] == [b"0"] and row.split()[3:4] == [b"1"]]
    require(slots == [[str(i).encode(), b"0", str(i).encode(), b"1"]
                      for i in range(1, n+1)], path)
    return n, pool, slots


def compare_xyz(ref, got, filename, start, sample, differences):
    a, b = [(p / filename).read_bytes().splitlines(keepends=True) for p in (ref, got)]
    if sample.startswith("cluster_growth-"):
        if filename == "trajectory.xyz":
            frames = growth_frames(a)
            if len(frames) == 12:
                require(frames[-1] == frames[-2], sample)
                frames = frames[start:-1]
            require(frames == growth_frames(b), sample)
        else:
            require(a == b, sample)
        return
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


def anchor_state(path):
    # One soluble body. Preserve both lists in file order, with a
    # separate product ID for each use of the reusable carrier slot.
    data = path.read_bytes()
    template, rest = data.split(b"#Reactions", 1)
    pool = template.splitlines()[-1].split()
    body = rest.split(b"#All Molecules and coordinates", 1)[1].splitlines()
    start = next(i for i, row in enumerate(body) if row.startswith(b"1 0 1 1 "))
    free, sites, peers = [row.split() for row in body[start+3:start+6]]
    count = int(sites[0])
    require(peers == [sites[0]] + [b"0"]*count and pool == ([b"0"] if count else [b"1", b"1"]), path)
    require(int(body[start+1].split()[3]) == count and body[start+6].strip() == b"7", path)
    species = []
    i = start+7
    for site in range(7):
        row = body[i].split()
        require(int(row[1]) == site, path)
        i += 2
        if row[-1] == b"1":
            require(str(site).encode() in sites[1:], path)
            species.append((row, body[i].split()))
            i += 1
    require(len(species) == count, path)
    return free, sites, peers, species, pool


def check_tables(src, got, start, multi=False):
    for file in TABLES:
        data = (src / file).read_bytes()
        actual = (got / file).read_bytes()
        if multi and file == "transition_matrix_time.dat":
            rows = data.splitlines(keepends=True)
            require(len(rows) == 36 and rows[-3:] == rows[-6:-3], src)
            data = b"".join(rows[start*3:-3])
        elif file == "transition_matrix_time.dat":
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
            skip = int(file == "observables_time.dat" and rows[0].count(b",") > 1)
            data = rows[0] + b"".join(rows[max(1, start+1-skip):12-skip])
        require(data == actual, (got, file))


def explicit_state(path):
    # Compare slot identity and each bound endpoint independently of
    # the component numbering chosen by a writer.
    header, rest = path.read_bytes().split(b"#All Molecules and coordinates", 1)
    require(b"numLipids = 1" in header.splitlines(), path)
    rows = rest.splitlines()
    n, live = map(int, rows[1].split())
    require(n == live and n in (3, 4), path)
    result = []
    i = 2
    for slot, width in enumerate([1, 2, 6, 6][:n]):
        number, empty, group, kind, cell = map(int, rows[i].split())
        require((number, empty, kind) == (slot, 0, min(2, slot)), path)
        require(list(map(int, rows[i+1].split()[1:])) == [int(slot == 0), 0, 0, 0, 0], path)
        require(int(rows[i+6]) == width, path)
        i += 7
        for site in range(width):
            row = rows[i].split()
            require(int(row[1]) == site and int(row[2]) == kind, path)
            i += 2
            if row[-1] == b"1":
                result.append((slot, site, int(row[0]), tuple(map(int, rows[i].split()))))
                i += 1
        i += 6
    return result


def check_case(run, cpp, name, starts, scratch):
    src = run / "source" / name
    dest = scratch / name
    dest.mkdir()
    seed = next((name[len(p):] for p in ("seed", "surface") if name.startswith(p)), "123")
    multi = name.startswith(("legacy_", "small_", "cluster_"))
    if multi:
        seed = name.split("_")[1].removeprefix("held").removeprefix("escape").removeprefix("partial")
        if not seed.isdigit():
            seed = "123"
    state = anchor_state if multi else transition_state
    if (src / "pip2.mol").exists() and name.startswith(("large_", "small_")):
        state = explicit_state
        multi = True
        seed = "123"
    if name == "cluster_growth":
        state = growth_state
    serial = run / "cargo/release/nerdss-rs"
    fresh = dest / "fresh"
    result, paired = [], []
    log_path = dest / "case.log" if run == scratch else run / f"{name}.log"
    with log_path.open("w") as log, (dest / "differences").open("w") as diffs:
        def rust(path, *args):
            subprocess.run([serial, "-f", "cpp.inp", "--serial-neighbors", "--export-cpp",
                            "--out", path, *args], cwd=src, stdout=log, stderr=log,
                           check=True, timeout=120)

        def check_rust(path, step, label):
            check_tables(src, path, step, multi)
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
            expected = state(src / text)
            require(state(fresh / text) == expected, (name, step, "fresh state"))
            save = path / "save"
            args = ["--import-cpp", text, "--cpp-rng", rng]
            rust(save, *args, "--until", str(step))
            same(src / rng, save / "rng_state")
            require(state(save / "restart.dat") == expected, (name, step, "saved state"))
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
            if step in starts:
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
    require(expected in (19, 22, 23, 24, 35, 38, 90) and len(names) == expected, names)
    starts = range(1, 10) if expected in (23, 24, 38, 90) else (1, 2, 5)

    def trial(name):
        if expected == 90:
            # Retain logs and summaries. Bound scratch space to one case
            # per worker instead of keeping thousands of duplicate files.
            with TemporaryDirectory(dir="/tmp", prefix="nerdss-anchors-") as tmp:
                return check_case(run, cpp, name, starts, Path(tmp))
        return check_case(run, cpp, name, starts, run)

    with ThreadPoolExecutor(max_workers=7) as pool:
        rows = list(pool.map(trial, names))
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
    require(failures == 0 and count == len(starts) * expected, "incomplete serial validation")


if __name__ == "__main__":
    main(Path(sys.argv[1]), Path(sys.argv[2]), *map(int, sys.argv[3:]))
