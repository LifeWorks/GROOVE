"""Extract shared carrier controls and only the rows affected by rounding."""
from pathlib import Path
import sys

from compare_short import CROSS_AXES, expected
from extract_adapter import write_case
from point_reference import root


def extract(run, out):
    if (run / "job.log").read_text().splitlines()[-1] != "exit=0":
        raise ValueError("unfinished five-type reference")
    base = root / "sample_inputs/clathrin_pioneer/test"
    original = (base / "parmscross.inp").read_text().splitlines()
    out.mkdir(parents=True, exist_ok=True)
    pairs = [f"{op}{ij}" for op in ("near", "join", "cycle") for ij in (12, 13, 22, 33)]
    targets = [f"leg{i}{op}" for i in range(1, 4) for op in ("held", "break")]
    name = b"Time (s),ae,ap,ee,ef,ff,fp,leg,tt\n"
    for case in ("population", "far", "wall", "anchor", "escape", "shared", "release",
                 "bridge_join", "bridge_cycle", "indirect_join", "indirect_cycle", "double",
                 *pairs, *targets, *(f"seed{i}" for i in [1, 2, 3, 4, 123])):
        source = run / case
        counts = write_case(source, out, base, original, name)
        if case in targets:
            pattern = [0, 0] + [1]*9 if case.endswith("held") else [0]+[0, 1]*5
            if [row[26+int(case[3])] for row in counts] != pattern:
                raise ValueError(f"missing adapter events in {case}")
        if case == "shared" and not any(row[20] == row[25] == 1 for row in counts):
            raise ValueError("missing shared carrier")
        save_rounding(source, out, case, CROSS_AXES)


def save_rounding(source, out, case, axes_by_case):
    if case in axes_by_case:
        xyz = expected("trajectory.xyz", (source / "DATA/trajectory.xyz").read_bytes())
        lines = []
        for row, axes in axes_by_case[case].items():
            cols = axes if isinstance(axes, tuple) else (axes,)
            lines.append(f"{row} {''.join(map(str, cols))} " + xyz[row].decode())
        (out / f"{case}.round").write_text("".join(lines))


if __name__ == "__main__":
    extract(*map(Path, sys.argv[1:]))
