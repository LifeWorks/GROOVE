"""Refresh only completed changing-population reference runs."""
from pathlib import Path
import shutil
import sys

job = Path(sys.argv[1]).resolve()
if (job / "job.log").read_text().splitlines()[-1] != "exit=0":
    raise SystemExit("incomplete reference job")
root = Path(__file__).resolve().parents[2]
dest = root / "rust/tests/fixtures/turnover"
dest.mkdir(parents=True, exist_ok=True)
for name in ["clock", "parent", "bound_parent"]:
    work = job / name
    for template in (root / "sample_inputs/VALIDATE_SUITE/clock_model").glob("*.mol"):
        assert template.read_bytes() == (work / template.name).read_bytes()
    assert len((work / "cpp.trace").read_text().splitlines()) == 12
    shutil.copyfile(work / "cpp.trace", dest / f"{name}.trace")
    shutil.copyfile(work / "short.inp", dest / f"{name}.inp")
    if (work / "start.txt").exists():
        shutil.copyfile(work / "start.txt", dest / f"{name}.txt")

# The long fixture is optional in earlier jobs that only ran the short cases.
if (job / "clock-123").is_dir():
    from extract import digest

    cases = []
    for seed in (123, 1, 2, 3):
        work = job / f"clock-{seed}"
        for template in (root / "sample_inputs/VALIDATE_SUITE/clock_model").glob("*.mol"):
            assert template.read_bytes() == (work / template.name).read_bytes()
        model = (work / "input.inp").read_text()
        if seed == 123:
            # Drop trailing whitespace inherited from the original input.
            long_input = "\n".join(line.rstrip() for line in model.splitlines()).rstrip()+"\n"
            (dest / "long.inp").write_text(long_input)
        data = work / "DATA"
        counts = (data / "copy_numbers_time.dat").read_bytes().splitlines(keepends=True)
        rows = (data / "trajectory.xyz").read_bytes().splitlines(keepends=True)
        starts = [i-1 for i, row in enumerate(rows) if row.startswith(b"iteration:")]
        assert len(starts) == 22 and len(counts) == 23
        assert counts[-1] == counts[-2] and rows[starts[-1]:] == rows[starts[-2]:starts[-1]]
        for i, j in zip(starts, starts[1:]):
            rows[i] = f"{j-i-2}\n".encode()
        cases.append(f"{seed} {digest(b''.join(counts[:-1]))} {digest(b''.join(rows[:starts[-1]]))}\n")
    (dest / "long.txt").write_text("".join(cases))
