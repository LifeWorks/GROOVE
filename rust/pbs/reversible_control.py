"""Paired single-body lifetime controls with the unsafe C++ removal channel disabled."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import re
import shutil
import subprocess
import sys

stock, rust = sys.argv[1:]
run = Path.cwd().parent
model = Path("cpp.inp").read_text().replace("nItr = 11", "nItr = 1001")
model = model.replace("checkPoint = 1", "checkPoint = 1000").replace("trajWrite = 1", "trajWrite = 1000")
model = model.replace("restartWrite = 10", "restartWrite = 1000")
model = model.replace("onRate3Dka = 0.00000104 ", "onRate3Dka = 0 ").replace("onRate3Dka = 13.0 ", "onRate3Dka = 0 ")


def trial(args):
    rate, seed = args
    case = run / f"{rate}-{seed}"
    case.mkdir()
    for file in ("IL.mol", "clat.mol", "start.txt"):
        shutil.copy(file, case)
    text, count = re.subn(r"offRatekb = 0\b", f"offRatekb = {rate}", model)
    assert count == 3
    (case / "cpp.inp").write_text(text)
    common = ["-f", "cpp.inp", "-s", str(seed), "-c", "start.txt"]
    results = []
    for exe, extra, folder in [(stock, [], "DATA"), (rust, ["--serial-neighbors", "--export-cpp", "--out", "rs"], "rs")]:
        with (case / f"{folder}.log").open("w") as log:
            subprocess.run([exe, *common, *extra], check=True, cwd=case, stdout=log, stderr=log, timeout=120)
        rows = (case / folder / "copy_numbers_time.dat").read_text().splitlines()[1:]
        if folder == "DATA":
            assert rows[-1] == rows[-2]
            rows.pop()
        assert len(rows) == 1001 and all(line.split(",")[2] == "1" for line in rows)
        occupancy = [9000 - int(line.split(",")[1]) for line in rows]
        assert all(0 <= n <= 3 for n in occupancy)
        results.append((rows, occupancy))
    first = next((i for i, n in enumerate(results[0][1]) if n), 0)
    releases = sum(a > 0 and b == 0 for a, b in zip(results[0][1], results[0][1][1:]))
    same = int(results[0][0] == results[1][0])
    stream = int((case/"RESTARTS/rng_state1000").read_bytes() == (case/"rs/rng_state").read_bytes())
    return rate, seed, first, sum(n > 0 for n in results[0][1]), releases, same, stream


with ThreadPoolExecutor(max_workers=4) as pool, (run / "control.tsv").open("w") as output:
    print("off\tseed\tfirst\toccupied\treleases\tcopies\trng", file=output)
    rows = list(pool.map(trial, [(rate, seed) for rate in (100000, 1000000) for seed in range(1,33)]))
    for row in rows:
        print(*row, sep="\t", file=output)
    assert all(row[-2:] == (1, 1) for row in rows)
