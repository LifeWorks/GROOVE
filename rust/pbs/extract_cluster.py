"""Check the collinear adapter and the order of surface retries."""
from pathlib import Path
import sys

from compare_short import CLUSTER_AXES
from extract_adapter import write_case
from extract_cross import save_rounding
from point_reference import root


def extract(run, out):
    if (run / "job.log").read_text().splitlines()[-1] != "exit=0":
        raise ValueError("unfinished cluster controls")
    base = root / "sample_inputs/clathrin_invitro_invivo/invivo"
    out.mkdir(parents=True, exist_ok=True)
    retries = [f"retry{i}_{flag}" for i in range(1, 4) for flag in ("true", "false")]
    for case in ("intrinsic", "macro", "far", "wall", "miss", "capture", "escape", *retries,
                 "prefix_true", "prefix_false", "held", "cycle"):
        source = run / case
        file = "parmsMacroRate.inp" if case == "macro" else "parms.inp"
        original = (base / file).read_text().splitlines()
        counts = write_case(source, out, base, original, b"Time (s),ap2Mem,leg\n")
        if case.startswith(("retry", "prefix")) or case in ("capture", "held", "cycle"):
            if [row[10] for row in counts] != [0]+[1]*10:
                raise ValueError(f"unexpected carrier count in {case}")
        if case in ("held", "cycle"):
            pattern = [0, 0]+[1]*9 if case == "held" else [0]+[0, 1]*5
            if [row[13] for row in counts] != pattern:
                raise ValueError(f"unexpected site events in {case}")
        save_rounding(source, out, case, CLUSTER_AXES)


if __name__ == "__main__":
    extract(*map(Path, sys.argv[1:]))
