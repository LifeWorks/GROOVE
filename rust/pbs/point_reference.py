"""Capture short serial C++ traces without using the Rust binary."""
from pathlib import Path
import re
import shutil
import struct
import subprocess
import sys

from extract import digest

root = Path(__file__).resolve().parents[2]
source = root / "sample_inputs/VALIDATE_SUITE/michaelis_menten"


def run_trace(work, exe, model, copies, steps, coords=None, seed=123, templates=source, timeout=60, sites=1, units=None, variable=False):
    work.mkdir()
    for template in templates.glob("*.mol"):
        shutil.copy(template, work)
    (work / "short.inp").write_text(model)
    cpp = model.replace("start parameters", "start parameters\n    RNGwrite = true")
    (work / "cpp.inp").write_text(cpp)
    args = [exe, "-f", "cpp.inp", "-s", str(seed)]
    if coords is not None:
        (work / "start.txt").write_text(coords)
        args.extend(["-c", "start.txt"])
    with (work / "cpp.log").open("w") as log:
        subprocess.run(args, cwd=work, stdout=log, stderr=subprocess.STDOUT,
                       check=True, timeout=timeout)
    data = work / "DATA"
    rows = (data / "trajectory.xyz").read_bytes().splitlines(keepends=True)
    counts = (data / "copy_numbers_time.dat").read_text().splitlines()
    width = 2 + ((sites + 1) * copies if units is None else units)
    frames = []
    start = 0
    for _ in range(steps+2):
        size = int(rows[start])+2
        assert size >= 2 and (variable or width == size)
        frames.append(rows[start:start+size])
        start += size
    assert start == len(rows) and frames[-1] == frames[-2]
    assert len(counts) == steps + 3 and counts[-1] == counts[-2]
    records = [counts[0] + "\n"]
    for step, count in enumerate(counts[1:-1]):
        frame = frames[step]
        assert frame[1].strip() == f"iteration: {step}".encode()
        cursor = "-"
        if step:
            state = (work / "RESTARTS" / f"rng_state{step}").read_bytes()
            assert struct.calcsize("@L") == 8 and len(state) == 5000
            cursor = struct.unpack_from("@i", state, 624*8)[0]
            assert 0 <= cursor <= 624
        records.append(f"{step} {cursor} {count} {digest(b''.join(frame))}\n")
    (work / "cpp.trace").write_text("".join(records))
    print(work.name, counts[0], counts[1:5], counts[-1], flush=True)


def coupled(run, exe):
    raw = (source / "michaelis.inp").read_text()
    for case in ["original", "convert", "return", "mixed", "many", "survive"]:
        fields = dict(nItr=11, timeWrite=1, trajWrite=1, restartWrite=10, checkPoint=1)
        model = raw
        copies = 117
        coords = None
        if case != "original":
            n = 4 if case == "many" else 1
            copies = 2*n
            fields.update(S=f"{n} (ser~U)", E=n, onRate3Dka=1e8, offRatekb=0, kcat=1e9)
            if case == "return":
                fields.update(offRatekb=1e9, kcat=0)
            if case == "many":
                fields.update(offRatekb=350000, kcat=350000)
            if case == "survive":
                fields.update(onRate3Dka=0.167, offRatekb=1, kcat=3)
            if case == "mixed":
                fields.update(S="1 (ser~U) 1 (ser~P)")
                copies += 1
            points = [("S", 30*i - 0.501) for i in range(n)]
            if case == "mixed":
                points.append(("S", 2.0))
            points.extend(("E", 30*i + 0.501) for i in range(n))
            shift = 45 if n == 4 else 0
            coords = "".join(f"ATOM  {i:5} COM  {kind:>3}  {i:4}    {x-shift:8.3f}{0:8.3f}{0:8.3f}\n"
                             for i, (kind, x) in enumerate(points, 1))
        for key, value in fields.items():
            sep = ":" if key in ("S", "E") else "="
            model, count = re.subn(rf"(?im)^ *{key} *{sep}.*$", f"    {key} {sep} {value}", model)
            assert count == 1, key
        model = "\n".join(line.rstrip() for line in model.splitlines()).rstrip() + "\n"
        run_trace(run / case, exe, model, copies, 10, coords)


def network(run, exe):
    templates = root / "rust/tests/fixtures/network"
    for path in sorted(templates.glob("*.inp")):
        coords = path.with_suffix(".txt").read_text()
        run_trace(run / path.stem, exe, path.read_text(), len(coords.splitlines()), 10,
                  coords, templates=templates)


if __name__ == "__main__":
    directory = Path(sys.argv[1]).resolve()
    binary = Path(sys.argv[2]).resolve()
    coupled(directory, binary)
    network(directory, binary)
