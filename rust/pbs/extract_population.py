"""Refresh the stage 6d fixtures from a completed population.pbs job."""
from pathlib import Path
import shutil
import sys

job = Path(sys.argv[1]).resolve()
if (job / "job.log").read_text().splitlines()[-1] != "exit=0":
    raise SystemExit("population job incomplete or failed")
fixtures = Path(__file__).resolve().parents[1] / "tests/fixtures/population"
fixtures.mkdir(parents=True, exist_ok=True)
shutil.copyfile(job / "binomial.txt", fixtures / "binomial.txt")
for case in ("population", "crowded", "thin", "many", "identical", "identical_macro", "identical_compete"):
    work = job / case
    if case != "identical":
        lines = (work / "short.inp").read_text().splitlines()
        (fixtures / f"{case}.inp").write_text("\n".join(line.rstrip() for line in lines).rstrip() + "\n")
    if case in {"identical_compete", "many"}:
        shutil.copyfile(work / "start.txt", fixtures / f"{case}.txt")
    trace = (work / "cpp.trace").read_text().splitlines()
    assert len(trace) == (11 if case.startswith("identical") else 26)
    if case == "thin":
        # Keep only the shared initial frame and evidence for the C++ overlap.
        trace = trace[:1]
        rows = (work / "DATA/trajectory.xyz").read_text().splitlines()
        start = 2 * 66
        assert rows[start+1] == "iteration: 2"
        points = [f"{i} " + " ".join(rows[start+2+2*i].split()[1:]) for i in (7, 31)]
        (fixtures / "thin-overlap.txt").write_text("\n".join(points) + "\n")
    (fixtures / f"{case}.trace").write_text("\n".join(trace) + "\n")
