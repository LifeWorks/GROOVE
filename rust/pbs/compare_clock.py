"""Compare short clock samples and native restart under PBS."""
from pathlib import Path
import re
import shutil
import subprocess
import sys

source = Path(__file__).resolve().parents[2] / "sample_inputs/VALIDATE_SUITE/clock_model"
job, cpp = (Path(x).resolve() for x in sys.argv[1:])
rust = job / "cargo/release/nerdss-rs"
text = (source / "clock_model.inp").read_text()
for field, value in dict(nItr=2001, timeWrite=100, trajWrite=100, restartWrite=2000).items():
    text, n = re.subn(rf"(?im)^ *{field} *=.*$", f"    {field} = {value}", text)
    assert n == 1


def read(path, legacy):
    counts = (path / "copy_numbers_time.dat").read_text().splitlines()
    rows = (path / "trajectory.xyz").read_bytes().splitlines(keepends=True)
    starts = [i-1 for i, row in enumerate(rows) if row.startswith(b"iteration:")]
    frames = [rows[a:b] for a, b in zip(starts, starts[1:] + [len(rows)])]
    if legacy:
        assert frames[-1] == frames[-2] and counts[-1] == counts[-2]
        frames.pop()
        counts.pop()
    assert len(frames) == 21 and len(counts) == 22
    for step, (row, frame) in enumerate(zip(counts[1:], frames)):
        assert frame[1].strip() == f"iteration: {step*100}".encode()
        values = [int(x) for x in row.split(",")[1:]]
        assert min(values) >= 0 and len(values) == 9
        assert values[2] + values[7] == values[3] + values[8] == 1
        assert 2*(sum(values[:6]) + 2*sum(values[6:])) == len(frame)-2
        if legacy:
            frame[0] = f"{len(frame)-2}\n".encode()
        else:
            assert int(frame[0]) == len(frame)-2
    return counts, frames


def compare(seed):
    work = job / f"clock-{seed}"
    work.mkdir()
    for template in source.glob("*.mol"):
        shutil.copy(template, work)
    (work / "input.inp").write_text(text)
    fresh = ["-s", str(seed)]
    for name, command in [
        ("rust", [rust, *fresh, "--out", "rust"]),
        ("first", [rust, *fresh, "--until", "997", "--out", "first"]),
        ("rest", [rust, "-r", "first/restart.rsdat", "--out", "rest"]),
        ("cpp", [cpp, *fresh]),
    ]:
        with (work / f"{name}.log").open("w") as log:
            subprocess.run([*command, "-f", "input.inp"], cwd=work, timeout=75, check=True,
                           stdout=log, stderr=subprocess.STDOUT)
    assert (work / "rust/restart.rsdat").read_bytes() == (work / "rest/restart.rsdat").read_bytes()
    counts, frames = read(work / "rust", False)
    expected, reference = read(work / "DATA", True)
    missed = [100*i for i, (a, b) in enumerate(zip(counts[1:], expected[1:])) if a != b]
    different = [100*i for i, (a, b) in enumerate(zip(frames, reference)) if a != b]
    print("seed", seed, "peak", max(len(f)//2-1 for f in frames), "first counts", missed[:1],
          "first XYZ", different[:1], "last", counts[-1], expected[-1], flush=True)
    return counts == expected and frames == reference


results = [compare(seed) for seed in (123, 1, 2, 3)]
assert all(results)
