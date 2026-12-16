"""Paired seeds for state-dependent point encounters and free changes."""
from pathlib import Path
import math
import shutil
import struct
import subprocess
import sys
from tempfile import TemporaryDirectory

from compare_short import differences


def run_pair(folder, cpp, rust, source, seed):
    for name in ("A.mol", "cpp.inp", "start.txt"):
        shutil.copy(source / name, folder)
    args = ["-f", "cpp.inp", "-s", str(seed), "-c", "start.txt"]
    for command in ([cpp, *args], [rust, *args, "--serial-neighbors", "--out", "serial"],
                    [rust, *args, "--out", "complete"]):
        with (folder / (command[0].name + ".log")).open("w") as log:
            subprocess.run(command, cwd=folder, stdout=log, stderr=subprocess.STDOUT,
                           timeout=20, check=True)
    mismatches = list(differences(folder, folder / "serial"))
    full = list(differences(folder, folder / "complete"))
    if source.name == "partial" and seed == 37:
        # A contact spans two serial z cells at the start of step 5.
        rows = (folder / "DATA/trajectory.xyz").read_text().splitlines()
        a, b = (list(map(float, rows[i].split()[1:])) for i in (26, 28))
        zcells = [int((z + 72.11) / (144.22 / 4)) for z in (a[2], b[2])]
        distance = math.dist(a, b)
        if abs(zcells[0] - zcells[1]) != 2 or not distance < 1 + 3 * math.sqrt(240):
            raise ValueError("expected a reachable contact two z cells apart")
        print("complete search", seed, distance, zcells, full, flush=True)
        if full != [("trajectory.xyz", 33)] + [("rng", i) for i in range(5, 11)]:
            raise ValueError("unexpected complete-search result")
        for where, cursor in ((folder, 111), (folder / "complete", 117)):
            data = (where / "RESTARTS/rng_state5").read_bytes()
            if struct.unpack_from("@i", data, 624*8)[0] != cursor:
                raise ValueError("unexpected step 5 cursor")
    elif full:
        mismatches.append(("complete", full))
    rows = (folder / "DATA/copy_numbers_time.dat").read_text().splitlines()[2:-1]
    counts = [tuple(map(int, row.split(",")[1:])) for row in rows]
    return counts, mismatches


def compare(run, cpp, rust, trace):
    failures = 0
    for name in ("partial", "chance"):
        first = free = bound = 0
        for seed in range(1, 65):
            with TemporaryDirectory(dir=run / "tmp") as scratch:
                folder = Path(scratch)
                try:
                    counts, errors = run_pair(folder, cpp, rust, trace / name, seed)
                except Exception:
                    shutil.copytree(folder, run / f"{name}-{seed}")
                    raise
                if name == "partial" and seed == 37:
                    shutil.copytree(folder, run / "grid-comparison")
                if errors:
                    print("mismatch", name, seed, errors, flush=True)
                    shutil.copytree(folder, run / f"{name}-{seed}")
                    failures += 1
                first += counts[0][2]
                bound += any(x[2] == 1 for x in counts)
                free += any(x[1] == 2 and all(not c[2] for c in counts[:i])
                            for i, x in enumerate(counts))
        print(name, "first joins", first, "ever bound", bound, "free changes", free, flush=True)
        if name == "partial" and not 0 < first < 64:
            raise ValueError("expected both first-step outcomes")
        if name == "chance" and not 0 < free < 64:
            raise ValueError("expected both free-state outcomes")
    if failures:
        raise ValueError(f"{failures} paired comparisons differ")


if __name__ == "__main__":
    compare(*map(Path, sys.argv[1:]))
