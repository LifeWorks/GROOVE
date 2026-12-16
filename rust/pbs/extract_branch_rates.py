"""Verify the serial converted rates and preserve trajectories as digests."""
from pathlib import Path
import sys

from assembly_reference import extract_case
from branch_rates import fixtures, prepare, templates

run = Path(sys.argv[1]).resolve()
assert (run / "job.log").read_text().splitlines()[-1] == "exit=0"
for mode in ("same", "distinct"):
    for label in ("macro", "rapid"):
        case = label + "-" + mode
        model, coords = prepare(mode, label == "rapid")
        assert (run / case / "short.inp").read_text() == model
        assert (run / case / "start.txt").read_text() == coords
        data = extract_case(run, None, fixtures, templates, case)
        rows = (data / "observables_time.dat").read_text().splitlines(keepends=True)
        assert len(rows) == 13 and rows[-1] == rows[-2]
        (fixtures / (case + "-observables.txt")).write_text("".join(rows[:-1]))
        if label == "rapid":
            assert {int(line.split(",")[1]) for line in rows[1:]} == {0, 1}
        else:
            # Forward and reverse rate rows of this seven-reaction serial schema.
            lines = (data / "restart.dat").read_bytes().splitlines()
            for i, rate in [(137, 168.83514146930895), (233, 111.31383168756264),
                            (355, 2033500.1016481658), (433, 1340696.5284691805)]:
                assert abs(float(lines[i-1])/rate - 1.) < 1e-12
