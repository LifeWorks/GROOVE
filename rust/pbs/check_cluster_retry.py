"""Check stock/probe trajectories, full streams and each physical retry."""
import csv
from hashlib import sha256
from pathlib import Path
import sys


def require(ok, context):
    if not ok:
        raise ValueError(context)


def decode(path):
    sweeps, retries = [], []
    for line in path.read_text().splitlines():
        tag, *data = line.split()
        if tag == "sweep":
            step, cursor, pairs = data
            order = pairs.split(",")
            sweeps.append((int(step), int(cursor), order))
        else:
            step, sub, index, before, after = map(int, data)
            require(tag == "retry" and sweeps and step == sweeps[-1][0], (path, line))
            order = sweeps[-1][2]
            require(0 <= index < len(order) and 0 <= sub < (10 if len(order) > 30 else 1)
                    and 0 <= before <= 624 and 0 <= after <= 624, (path, line))
            retries.append((step, sub, order[index], before, after, index))
    return sweeps, retries


def checks(base, three, original, dest):
    cases = ["retry1_true", "retry2_true", "retry3_true", "prefix_true"]
    cases.extend(f"dual{i}" for i in range(1, 13))
    cases.extend(f"three{i}" for i in range(1, 65))
    summary, events, orders = [], [], []
    for name in cases:
        case = (three if name.startswith("three") else base)/name
        stock = original/name if name.endswith("_true") else case/"stock"
        rust = case/"rs/out"
        digest = sha256()
        for i in range(1, 11):
            key = f"RESTARTS/rng_state{i}"
            data = (stock/key).read_bytes()
            require(len(data) == 5000 and data == (case/key).read_bytes()
                    == (rust/key).read_bytes(), (name, key))
            digest.update(data)
        for filename in ("trajectory.xyz", "copy_numbers_time.dat"):
            data = (stock/"DATA"/filename).read_bytes()
            require(data == (case/"DATA"/filename).read_bytes(), (name, filename, "probe"))
            rows = data.splitlines(keepends=True)
            frame = int(rows[0]) + 2 if filename.endswith(".xyz") else 1
            require(len(rows) == 12*frame + int(frame == 1)
                    and rows[-frame:] == rows[-2*frame:-frame]
                    and b"".join(rows[:-frame]) == (rust/filename).read_bytes(),
                    (name, filename))
            digest.update(data)
        a, left = decode(case/"cpp")
        b, right = decode(case/"rust")
        if not name.startswith("dual"):
            require(a == b, (name, "ordered sweeps"))
        require([r[:-1] for r in left] == [r[:-1] for r in right], (name, left, right))
        for n, (cpp, rs) in enumerate(zip(left, right), 1):
            events.append((name, n, *cpp, rs[-1]))
        for engine, sweeps in (("cpp", a), ("rust", b)):
            for n, (step, cursor, pairs) in enumerate(sweeps, 1):
                orders.append((name, engine, n, step, cursor, ",".join(pairs)))
        summary.append((name, len(a), len(b), int(a == b), len(left), digest.hexdigest()))
    dest.mkdir(exist_ok=True, parents=True)
    for file, header, rows in (
            ("clusters", "case cpp rust same_order retries sha256", summary),
            ("retries", "case number step substep pair before after cpp_index rust_index", events),
            ("sweeps", "case engine number step cursor order", orders)):
        with (dest/(file+".tsv")).open("w", newline="") as out:
            writer = csv.writer(out, delimiter="\t", lineterminator="\n")
            writer.writerow(header.split())
            writer.writerows(rows)
    print(len(summary), "controls,", len(events), "matched retries")


if __name__ == "__main__":
    checks(*map(Path, sys.argv[1:]))
