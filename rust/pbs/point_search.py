"""Compare point search across the 128-particle cutoff on an allocated node."""
import csv
from pathlib import Path
import shutil
import statistics
import subprocess
import time


def run(engine, case, seed):
    output = case / engine
    cmd = ["timeout", "--kill-after=5s", "30s", "/usr/bin/time",
           "-o", case / (engine + ".peak"), "-f", "%M",
           Path("cargo-" + engine) / "release/nerdss-rs", "-f", case / "model.inp",
           "-s", str(seed), "--out", output]
    with (case / (engine + ".log")).open("w") as log:
        start = time.monotonic()
        subprocess.run(cmd, check=True, stdout=log, stderr=subprocess.STDOUT)
        elapsed = time.monotonic() - start
    return elapsed, int((case / (engine + ".peak")).read_text())


def main():
    fixtures = Path("current/rust/tests/fixtures/pair")
    text = (fixtures / "short.inp").read_text()
    for old, new in [("nItr = 11", "nItr = 501"), ("timeWrite = 1", "timeWrite = 10"),
                     ("trajWrite = 1", "trajWrite = 500"), ("99.15", "20000")]:
        assert text.count(old) == 1
        text = text.replace(old, new)
    with Path("results.csv").open("w", newline="") as stream:
        writer = csv.writer(stream)
        writer.writerow(["points", "seed", "grid_s", "current_s", "grid_KiB", "current_KiB"])
        for n in (16, 32, 64, 96, 128, 130, 256):
            length = 100 * (n / 64) ** (1 / 3)
            model = text.replace("939.993", f"{length:.9f}").replace(": 1", f": {n // 2}")
            times = {"grid": [], "current": []}
            peaks = {"grid": [], "current": []}
            for seed in (1, 2, 3, 4):
                case = Path(f"n{n}-s{seed}")
                case.mkdir()
                (case / "model.inp").write_text(model)
                for template in fixtures.glob("*.mol"):
                    shutil.copy(template, case)
                for engine in (["grid", "current"] if seed % 2 else ["current", "grid"]):
                    elapsed, peak = run(engine, case, seed)
                    times[engine].append(elapsed)
                    peaks[engine].append(peak)
                subprocess.run(["diff", "-qr", case / "grid", case / "current"], check=True)
                writer.writerow([n, seed, times["grid"][-1], times["current"][-1],
                                 peaks["grid"][-1], peaks["current"][-1]])
                stream.flush()
            print(n, *(statistics.median(samples) for samples in times.values()),
                  *(max(samples) for samples in peaks.values()), flush=True)


if __name__ == "__main__":
    main()
