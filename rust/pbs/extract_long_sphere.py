"""Freeze only serial occupancy trajectories, event totals and RNG digests."""
from pathlib import Path
import sys

from extract import digest
from long_sphere import additional_seeds, cases, measurements, seeds, steps

if len(sys.argv) not in (2, 3) or (len(sys.argv) == 3 and sys.argv[2] != "--holdout"):
    raise SystemExit("usage: extract_long_sphere.py JOB_DIR [--holdout]")
holdout = len(sys.argv) == 3
group = additional_seeds if holdout else seeds
run = Path(sys.argv[1]).resolve()
assert (run / "job.log").read_text().splitlines()[-1] == "exit=0"
out = Path(__file__).resolve().parents[1] / "tests/fixtures/sphere_rod"
rows = ["case seed events bound_steps occupancy_hash rng_hash"]
for label, (template, r) in cases.items():
    for mode in ("capture", "cycle"):
        name = label+"-"+mode
        for seed in group:
            work = run / f"{name}-{seed}"
            for f in template.glob("*.mol"):
                assert f.read_bytes() == (work / f.name).read_bytes()
            text = (out / (name+".inp")).read_text()
            text = text.replace("nItr = 11", f"nItr = {steps+1}")
            text = text.replace("checkPoint = 1", "RNGwrite = true\n    checkPoint = 500")
            text = text.replace("restartWrite = 10", "restartWrite = 500")
            assert text == (work / "short.inp").read_text()
            assert (out / (name+".txt")).read_bytes() == (work / "start.txt").read_bytes()
            data = work / "DATA"
            _, states, events, _ = measurements(data, r, True)
            rng = (data / "rng_state").read_bytes()
            assert len(rng) == 5000 and len(states) == steps+1
            rows.append(f"{name} {seed} {events} {sum(states)} {digest(bytes(states))} {digest(rng)}")
(out / ("holdout.txt" if holdout else "long.txt")).write_text("\n".join(rows)+"\n")
