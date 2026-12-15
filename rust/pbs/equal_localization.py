"""Serial explicit localization at equal in-plane mobilities."""
from pathlib import Path
import sys

from localization import prepare
from point_reference import run_trace

source = Path(__file__).resolve().parents[2] / "sample_inputs/membrane_rev_localization/SmallBox/SlowDsol"
modes = ("free", "pair", "paircycle", "mem", "memcycle", "population")

if __name__ == "__main__":
    run, exe = (Path(x).resolve() for x in sys.argv[1:])
    for mode in modes:
        model, copies, units, coords = prepare((source / "parms.inp").read_text(), "equal", mode, False, run)
        run_trace(run / ("equal-"+mode), exe, model, copies, 10, coords, templates=source, units=units)
