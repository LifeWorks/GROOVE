"""Extract cumulative C++ association tables from point_reference.pbs."""
from pathlib import Path
import sys

job = Path(sys.argv[1]).resolve()
if (job / "job.log").read_text().splitlines()[-1] != "exit=0":
    raise SystemExit("incomplete reference job")
fixtures = Path(__file__).resolve().parents[1] / "tests/fixtures"
out = fixtures / "events"
out.mkdir(exist_ok=True)
for path in sorted((fixtures / "network").glob("*.inp")):
    work = job / path.stem
    assert path.read_bytes() == (work / "short.inp").read_bytes()
    assert path.with_suffix(".txt").read_bytes() == (work / "start.txt").read_bytes()
    data = work / "DATA"
    pairs = (data / "bound_pair_time.dat").read_text().splitlines(keepends=True)
    assert len(pairs) == 13 and pairs[-2] == pairs[-1]
    events = []
    for line in (data / "event_counters_time.dat").read_text().splitlines(keepends=True):
        if line.startswith("time (s): "):
            events.append([])
        events[-1].append(line)
    assert len(events) == 12 and events[-2] == events[-1]
    for index, block in enumerate(events[:-1]):
        hits = int(pairs[index+1].split()[-1])
        assert block[1:] == ([f"3D dimers: {hits}\n"] if hits else [])
    (out / f"{path.stem}-pairs.txt").write_text("".join(pairs[:-1]))
    (out / f"{path.stem}-events.txt").write_text("".join(sum(events[:-1], [])))
