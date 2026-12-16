"""Single-process, alternating-order benchmark for independent points under PBS."""
import csv
import hashlib
from pathlib import Path
import shutil
import statistics
import subprocess
import time


def run(exe, case, seed, model, template):
    case.mkdir()
    (case / "short.inp").write_text(model)
    shutil.copy(template, case)
    command = ["timeout", "--kill-after=5s", "120s", "/usr/bin/time", "-o", "peak.txt", "-f", "%M", exe,
               "-f", "short.inp", "-s", str(seed)]
    with (case / "output.log").open("w") as log:
        start = time.monotonic()
        proc = subprocess.run(command, cwd=case, stdout=log, stderr=subprocess.STDOUT)
        elapsed = time.monotonic() - start
        proc.check_returncode()
    peak = int((case / "peak.txt").read_text())
    data = case / "DATA"
    with (data / "copy_numbers_time.dat").open() as stream:
        header, *rows = csv.reader(stream)
    assert header == ["Time (s)", "A(ser~U)", "A(ser~P)"]
    if len(rows) == 18 and rows[-1] == rows[-2]:
        rows.pop()
    assert len(rows) == 17
    for i, (stamp, u, p) in enumerate(rows):
        assert abs(float(stamp) - i * 5e-7) < 1e-15
        assert int(u) >= 0 and int(p) >= 0 and int(u) + int(p) == 5000
    hashes = []
    for name in ("initial_crds.xyz", "final_coords.xyz"):
        with (data / name).open("rb") as stream:
            assert int(stream.readline()) == 10000
            stream.readline()
            coords = stream.read()
            assert coords.count(b"\n") == 10000
            hashes.append(hashlib.sha256(coords).digest())
    rng = (data / "rng_state").read_bytes()
    assert rng
    return [rows, *hashes, rng], elapsed, peak


def main():
    root = Path.cwd()
    template = root / "source/sample_inputs/VALIDATE_SUITE/unimolecular_reverse/A.mol"
    model = (root / "source/rust/tests/fixtures/unimolecular_reverse/short.inp").read_text()
    for old, new in [("nItr = 40", "nItr = 81\n    RNGwrite = true"),
                     ("A:108", "A:5000"), ("trajWrite = 10", "trajWrite = 80")]:
        assert model.count(old) == 1
        model = model.replace(old, new)
    programs = {"cpp": root / "bin/nerdss", "rust": root / "cargo/release/nerdss-rs"}
    times = {key: [] for key in programs}
    peaks = {key: [] for key in programs}
    folder = root / "points"
    folder.mkdir()
    matches = []
    with (folder / "results.csv").open("w", newline="") as stream:
        writer = csv.writer(stream)
        writer.writerow(["seed", "counts", "initial", "final", "rng",
                         "cpp_s", "rust_s", "cpp_KiB", "rust_KiB"])
        for seed in range(1, 7):
            results = {}
            for key in (["cpp", "rust"] if seed % 2 else ["rust", "cpp"]):
                result, elapsed, peak = run(programs[key], folder / f"{key}-{seed}",
                                            seed, model, template)
                results[key] = result
                times[key].append(elapsed)
                peaks[key].append(peak)
            equal = [a == b for a, b in zip(results["cpp"], results["rust"])]
            matches.append(equal)
            writer.writerow([seed, *equal, times["cpp"][-1], times["rust"][-1],
                             peaks["cpp"][-1], peaks["rust"][-1]])
            stream.flush()
    print("Independent counts, initial, final, RNG matches", list(map(sum, zip(*matches))))
    for key in programs:
        print(key, "median seconds", statistics.median(times[key]),
              "max peak KiB", max(peaks[key]))
    if not all(map(all, matches)):
        raise RuntimeError("inspect unmatched independent outputs in points/results.csv")


if __name__ == "__main__":
    main()
