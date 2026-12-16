"""PBS-only paired run of the serial C++ reference and native Rust solver."""
import csv
import hashlib
from pathlib import Path
import shutil
import statistics
import subprocess
import sys
import time

fixtures = Path(__file__).resolve().parents[1] / "tests/fixtures/pair"
run = Path(sys.argv[1]).resolve()
executables = {"cpp": run / "bin/nerdss", "rust": run / "cargo/release/nerdss-rs"}
root = run / "comparison"
root.mkdir()
text = (fixtures / "short.inp").read_text()
for old, new in [
    ("nItr = 11", "nItr = 501"),
    ("timeWrite = 1", "timeWrite = 10"),
    ("trajWrite = 1", "trajWrite = 500"),
    ("restartWrite = 1000000", "restartWrite = 500\n    checkPoint = 500"),
    ("939.993", "100"), (": 1", ": 32"), ("99.15", "20000"),
]:
    assert old in text
    text = text.replace(old, new)
(root / "paired.inp").write_text(text)
for template in fixtures.glob("*.mol"):
    shutil.copy(template, root)
for path in sorted(root.glob("*.*")):
    print(hashlib.sha256(path.read_bytes()).hexdigest(), path.name)


def execute(engine, seed):
    work = root / f"{engine}-{seed}"
    work.mkdir()
    for path in root.glob("*.*"):
        if path.suffix in (".inp", ".mol"):
            shutil.copy(path, work)
    # A timeout on subprocess.run polls for exit, rounding short timings
    # up to the next poll. Use a watchdog and wait for normal process exit.
    command = ["timeout", "--kill-after=5s", "90s", "/usr/bin/time", "-f", "%M", "-o", "peak-kib",
               executables[engine], "-f", "paired.inp", "-s", str(seed)]
    with (work / "engine.log").open("w") as log:
        start = time.monotonic()
        subprocess.run(command, cwd=work, check=True,
                       stdout=log, stderr=subprocess.STDOUT)
        elapsed = time.monotonic() - start
    data = work / "DATA"
    with (data / "copy_numbers_time.dat").open() as stream:
        rows = list(csv.reader(stream))
    assert rows[0] == ["Time (s)", "A(a)", "R(r)", "A(a!1).R(r!1)"]
    rows = rows[1:]
    if engine == "cpp" and rows[-1] == rows[-2]:
        rows.pop()
    assert len(rows) == 51
    counts = []
    for i, (t, a, r, bound) in enumerate(rows):
        assert abs(float(t) - i * 1e-6) < 1e-15
        assert 0 <= int(bound) <= 32 and int(a) == int(r) == 32 - int(bound)
        counts.append(int(bound))
    initial = (data / "initial_crds.xyz").read_bytes().splitlines()[2:]
    return counts, elapsed, int((work / "peak-kib").read_text()), initial


def compare():
    differences = []
    times = {name: [] for name in executables}
    peaks = {name: [] for name in executables}
    matching = 0
    with (root / "results.csv").open("w", newline="") as stream:
        writer = csv.writer(stream)
        writer.writerow(["seed", "initial_xyz_equal", "first_count_difference_step",
                         "cpp_bound", "rust_bound", "cpp_s", "rust_s", "cpp_KiB", "rust_KiB"])
        for seed in range(1, 25):
            counts, initial = {}, {}
            for engine in (["cpp", "rust"] if seed % 2 else ["rust", "cpp"]):
                counts[engine], seconds, peak, initial[engine] = execute(engine, seed)
                times[engine].append(seconds)
                peaks[engine].append(peak)
            a, b = counts["cpp"], counts["rust"]
            first = next((10*i for i, pair in enumerate(zip(a, b)) if pair[0] != pair[1]), None)
            matching += first is None
            differences.append(b[-1] - a[-1])
            writer.writerow([seed, initial["cpp"] == initial["rust"], first, a[-1], b[-1],
                             times["cpp"][-1], times["rust"][-1], peaks["cpp"][-1], peaks["rust"][-1]])
            stream.flush()
    mean = statistics.mean(differences)
    se = statistics.stdev(differences) / len(differences)**0.5
    print("Matching full count series", matching, "of", len(differences))
    print("Rust minus C++ final pairs, mean", mean, "paired SE", se)
    for engine in executables:
        print(engine, "median seconds", statistics.median(times[engine]),
              "max peak KiB", max(peaks[engine]))
    if abs(mean) > 6 * se:
        raise RuntimeError("investigate paired difference above six standard errors")


if __name__ == "__main__":
    compare()
