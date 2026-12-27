"""Three common serial workloads. Only the two PBS build copies receive clocks."""
import csv
import difflib
import hashlib
import math
import os
from pathlib import Path
import re
import shutil
import statistics
import subprocess
import sys
import time

root = Path.cwd()
bins = {"cpp": root / "bin/nerdss", "rust": root / "cargo/release/nerdss-rs"}
# Input, declared iterations (step zero is the initial frame), dt, atom count
cases = {
    "free": ("unimolecular_reverse/uni_reverse.inp", 10000, 0.1, 216),
    "pair": ("bimolecular_reversible/rev_3D/parms3d.inp", 2000, 0.1, 4000),
    "rigid": ("trimer/parm_hetTri.inp", 1000, 0.3, 900),
}
seed = "123"
clock = "GROOVE_LOOP_NS="


def fingerprint(data):
    return hashlib.sha256(data).hexdigest()


def instrument(path, edits, patch):
    original = path.read_text()
    changed = original
    for old, new in edits:
        assert changed.count(old) == 1, old
        changed = changed.replace(old, new)
    patch.writelines(difflib.unified_diff(original.splitlines(True), changed.splitlines(True),
                                          str(path), str(path) + ".timed"))
    path.write_text(changed)


def prepare():
    with Path("clocks.diff").open("w") as patch:
        start = "  for (simItr += 1; simItr < params.nItr; ++simItr) {"
        end = "  } // end iterating over time steps"
        instrument(Path("EXEs/nerdss.cpp"), [
            (start, "  const auto grooveStart = std::chrono::steady_clock::now();\n" + start),
            (end, end + "\n  const auto grooveEnd = std::chrono::steady_clock::now();\n"
             '  std::cerr << "GROOVE_LOOP_NS=" << std::chrono::duration_cast<std::chrono::nanoseconds>'
             '(grooveEnd - grooveStart).count() << "\\n";')
        ], patch)
        start = "        let start = self.iteration;\n        loop {"
        end = "            let edge = i == start || i == end;"
        advance = "            step(self)?;"
        instrument(Path("source/rust/src/output.rs"), [
            (start, "        let mut groove_start: Option<std::time::Instant> = None;\n" + start),
            (end, '            if i == end { eprintln!("GROOVE_LOOP_NS={}", '
             'groove_start.unwrap().elapsed().as_nanos()); }\n' + end),
            (advance, "            if i == start { groove_start = Some(std::time::Instant::now()); }\n" + advance)
        ], patch)
    prepare_inputs()


def prepare_inputs():
    for name, (relative, n, _, _) in cases.items():
        path = Path("source/sample_inputs/VALIDATE_SUITE") / relative
        target = Path("inputs") / name
        target.mkdir(parents=True)
        for template in sorted(path.parent.glob("*.mol")):
            shutil.copyfile(template, target / template.name)
        text = path.read_text()
        options = {"nItr": n, "timeWrite": 100, "trajWrite": 500, "restartWrite": 1000000,
                   "checkPoint": 10000000, "pdbWrite": -1, "RNGwrite": 1}
        for key, value in options.items():
            pattern = rf"^[ \t]*{key}[ \t]*=[^\n]*$"
            line = f"    {key} = {value}"
            text, found = re.subn(pattern, line, text, flags=re.M | re.I)
            if not found:
                assert text.count("end parameters") == 1
                text = text.replace("end parameters", line + "\nend parameters")
            else:
                assert found == 1
        (target / "model.inp").write_text(text)


def read_xyz(filename, atoms):
    rows = filename.read_bytes().splitlines()
    assert int(rows[0]) == atoms == len(rows) - 2, filename
    coords = []
    for row in rows[2:]:
        label, *fields = row.split()
        xyz = tuple(map(float, fields))
        assert len(xyz) == 3 and all(map(math.isfinite, xyz))
        coords.append((label, xyz))
    return coords, fingerprint(b"\n".join(rows[2:]))


def conserved(name, headers, values):
    assert min(values.values()) >= 0
    if name == "free":
        assert values["A(ser~U)"] + values["A(ser~P)"] == 108
        return values["A(ser~P)"]
    totals = {}
    products = 0
    for label in headers:
        sites = label.split(".")
        if len(sites) > 1:
            products += values[label]
        for site in sites:
            key = site.replace("!1", "")
            totals[key] = totals.get(key, 0) + values[label]
    expected = ({"A(a)": 1000, "R(r)": 1000} if name == "pair" else
                {f"{t}({t.lower()}{i})": 100 for t in "ABC" for i in (1, 2)})
    assert totals == expected, (name, totals, expected)
    return products


def read_result(name, folder, kind, sample, records):
    data = folder / "DATA"
    _, n, dt, atoms = cases[name]
    with (data / "copy_numbers_time.dat").open() as stream:
        header, *rows = csv.reader(stream)
    if len(rows) >= 2 and rows[-1] == rows[-2]:
        rows.pop()
    assert len(set(header)) == len(header)
    stamps = [*range(0, n, 100), n - 1]
    assert len(stamps) == len(rows), (name, kind, len(rows), len(stamps))
    copies = []
    for step, row in zip(stamps, rows):
        assert len(row) == len(header)
        assert abs(float(row[0]) - step * dt * 1e-6) < 1e-15, (step, row)
        values = dict(zip(header[1:], map(int, row[1:])))
        signal = conserved(name, header[1:], values)
        records.writerow([name, sample, kind, step, row[0], signal, ",".join(header[1:]), ",".join(row[1:])])
        copies.append(values)
    initial, start_hash = read_xyz(data / "initial_crds.xyz", atoms)
    final, end_hash = read_xyz(data / "final_coords.xyz", atoms)
    rng = (data / "rng_state").read_bytes()
    assert len(rng) == 5000
    return copies, initial, final, (start_hash, end_hash, fingerprint(rng[:4996]))


def xyz_delta(a, b):
    assert len(a) == len(b)
    assert [k for k, _ in a] == [k for k, _ in b]
    return max(abs(l - r) for (_, u), (_, v) in zip(a, b) for l, r in zip(u, v))


def run_sample(name, sample, kind, records, times, cpu):
    folder = Path("runs") / name / f"{kind}-{sample}"
    shutil.copytree(Path("inputs") / name, folder)
    log = folder / "solver.log"
    with log.open("w") as output:
        before = time.monotonic_ns()
        proc = subprocess.run([bins[kind], "-f", "model.inp", "-s", seed], cwd=folder,
                              stdout=output, stderr=subprocess.STDOUT, timeout=270)
        elapsed = time.monotonic_ns() - before
    observed = re.findall(clock + r"(\d+)", log.read_text())
    if proc.returncode or len(observed) != 1:
        times.writerow([name, sample, kind, cpu, proc.returncode, elapsed, "-", "-", "-", "-"])
        raise RuntimeError((name, sample, kind, proc.returncode, observed))
    loop = int(observed[0])
    assert elapsed >= loop > 0
    result = read_result(name, folder, kind, sample, records)
    times.writerow([name, sample, kind, cpu, 0, elapsed, loop, *result[-1]])
    print(name, sample, kind, elapsed, loop, flush=True)
    return result, (elapsed / 1e9, loop / 1e9)


def compare(times, records, agreement, summary):
    cpu = min(os.sched_getaffinity(0))
    os.sched_setaffinity(0, {cpu})
    assert os.sched_getaffinity(0) == {cpu}
    print("Pinned CPU", cpu, flush=True)
    times.writerow("case repeat engine cpu exit wall_ns loop_ns initial_sha256 final_sha256 rng4996_sha256".split())
    records.writerow("case repeat engine iteration time_s products_or_P species counts".split())
    agreement.writerow("case repeat equal_samples samples initial_max_nm final_max_nm rng_equal final_counts_equal".split())
    summary.writerow("case phase cpp_min_s cpp_median_s cpp_max_s rust_min_s rust_median_s rust_max_s speedup".split())
    for name in cases:
        fixed = {}
        measured = {e: [] for e in bins}
        for sample in range(4):
            results = {}
            for kind in (("rust", "cpp") if sample % 2 == 0 else ("cpp", "rust")):
                result, durations = run_sample(name, sample, kind, records, times, cpu)
                if sample:
                    assert fixed[kind] == result, (name, kind, "repeat results differ")
                    measured[kind].append(durations)
                else:
                    fixed[kind] = result
                results[kind] = result
            a, b = results["cpp"], results["rust"]
            same = sum(c == r for c, r in zip(a[0], b[0]))
            disagreement = xyz_delta(a[1], b[1]), xyz_delta(a[2], b[2])
            agreement.writerow([name, sample, same, len(a[0]), *disagreement,
                                int(a[3][2] == b[3][2]), int(a[0][-1] == b[0][-1])])
            assert a[0][0] == b[0][0]
            if name == "free":
                assert same == len(a[0]) and a[3][2] == b[3][2] and disagreement == (0, 0)
        for index, label in enumerate(["wall", "loop"]):
            cpp, rust = (sorted(row[index] for row in measured[k]) for k in ("cpp", "rust"))
            summary.writerow([name, label, *cpp, *rust, statistics.median(cpp) / statistics.median(rust)])


if __name__ == "__main__":
    if sys.argv[1] == "prepare":
        prepare()
    else:
        assert sys.argv[1] == "compare"
        handles = [Path(f"{name}.tsv").open("w", buffering=1)
                   for name in ("timings", "output_rows", "agreement", "summary")]
        try:
            compare(*(csv.writer(f, delimiter="\t", lineterminator="\n") for f in handles))
        finally:
            for f in handles:
                f.close()
