"""Extract successful planar or mixed-dimensional reference jobs."""
from pathlib import Path
import sys

root = Path(__file__).resolve().parents[2]
models = root / "sample_inputs/VALIDATE_SUITE/bimolecular_reversible"
out = root / "rust/tests/fixtures"
serial = Path(sys.argv[1]).resolve()
assert (serial / "job.log").read_text().splitlines()[-1] == "exit=0"
files = {}
if sys.argv[2] == "--mixed":
    out /= "mixed"
    models /= "rev_3Dto2D"
    label = "3Dto2D"
    cases = ("normal", "oblique", "cycle", "weak", "population")
else:
    integral = Path(sys.argv[2]).resolve()
    out /= "plane"
    models /= "rev_2D"
    label = "2D"
    cases = ("contact", "cycle", "population")
    for job, name, count in [(serial, "grid.txt", 120), (integral, "mass.txt", 24)]:
        assert (job / "job.log").read_text().splitlines()[-1] == "exit=0"
        files[name] = (job / name).read_text()
        assert len(files[name].splitlines()) == count
for name in cases:
    work = serial / name
    for mol in models.glob("*.mol"):
        assert mol.read_bytes() == (work / mol.name).read_bytes()
    model = (work / "short.inp").read_text()
    files[name + ".inp"] = "\n".join(line.rstrip() for line in model.splitlines()).rstrip() + "\n"
    files[name + ".trace"] = (work / "cpp.trace").read_text()
    assert len(files[name + ".trace"].splitlines()) == 12
    if name != "population":
        files[name + ".txt"] = (work / "start.txt").read_text()
    data = work / "DATA"
    pairs = (data / "bound_pair_time.dat").read_text().splitlines(keepends=True)
    assert len(pairs) == 13 and pairs[-1] == pairs[-2]
    events = []
    for line in (data / "event_counters_time.dat").read_text().splitlines(keepends=True):
        if line.startswith("time (s): "):
            events.append([])
        events[-1].append(line)
    assert len(events) == 12 and events[-1] == events[-2]
    for i, block in enumerate(events[:-1]):
        hits = int(pairs[i+1].split()[-1])
        assert block[1:] == ([f"{label} dimers: {hits}\n"] if hits else [])
    files[name + "-pairs.txt"] = "".join(pairs[:-1])
    files[name + "-events.txt"] = "".join(sum(events[:-1], []))
out.mkdir(exist_ok=True)
for name, text in files.items():
    (out / name).write_text(text)
