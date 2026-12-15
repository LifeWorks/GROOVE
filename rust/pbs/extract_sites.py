"""Validate the duplicate C++ endpoints before freezing two-site records."""
from pathlib import Path
import sys

run = Path(sys.argv[1]).resolve()
root = Path(__file__).resolve().parents[2]
assert (run / "job.log").read_text().splitlines()[-1] == "exit=0"
out = root / "rust/tests/fixtures/sites"
out.mkdir(exist_ok=True)
for template in ("homoTrimer", "hexamer"):
    for name in ("free", "contact", "cycle", "population"):
        case = template + "-" + name
        source = run / case
        for mol in (root / "sample_inputs/VALIDATE_SUITE" / template).glob("*.mol"):
            assert mol.read_bytes() == (source / mol.name).read_bytes()
        assert len((source / "cpp.trace").read_text().splitlines()) == 12
        for path in ["cpp.trace", "short.inp", "start.txt"]:
            file = source / path
            if file.exists():
                (out / (case + file.suffix)).write_bytes(file.read_bytes())
        data = source / "DATA"
        pairs = (data / "bound_pair_time.dat").read_text().splitlines(keepends=True)
        assert len(pairs) == 13 and pairs[-1] == pairs[-2]
        events = []
        for line in (data / "event_counters_time.dat").read_text().splitlines(keepends=True):
            if line.startswith("time (s): "):
                events.append([])
            events[-1].append(line)
        assert len(events) == 12 and events[-1] == events[-2]
        (out / (case + "-pairs.txt")).write_text("".join(pairs[:-1]))
        (out / (case + "-events.txt")).write_text("".join(sum(events[:-1], [])))
