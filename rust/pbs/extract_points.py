"""Refresh the point-pair state fixtures from a successful C++-only job."""
from pathlib import Path
import shutil
import sys

job = Path(sys.argv[1]).resolve()
if (job / "job.log").read_text().splitlines()[-1] != "exit=0":
    raise SystemExit("incomplete point reference job")
dest = Path(__file__).resolve().parents[1] / "tests/fixtures/coupled"
dest.mkdir(parents=True, exist_ok=True)
for name in ["original", "convert", "return", "many", "mixed", "survive"]:
    work = job / name
    assert len((work / "cpp.trace").read_text().splitlines()) == 12
    shutil.copyfile(work / "cpp.trace", dest / f"{name}.trace")
    shutil.copyfile(work / "short.inp", dest / f"{name}.inp")
    if (work / "start.txt").exists():
        shutil.copyfile(work / "start.txt", dest / f"{name}.txt")
network = dest.parent / "network"
for path in sorted(network.glob("*.inp")):
    work = job / path.stem
    assert path.read_bytes() == (work / "short.inp").read_bytes()
    assert path.with_suffix(".txt").read_bytes() == (work / "start.txt").read_bytes()
    for template in network.glob("*.mol"):
        assert template.read_bytes() == (work / template.name).read_bytes()
    assert len((work / "cpp.trace").read_text().splitlines()) == 12
    shutil.copyfile(work / "cpp.trace", path.with_suffix(".trace"))
