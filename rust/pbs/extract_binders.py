"""Freeze independent serial controls for the dual-binder networks."""
from pathlib import Path
import sys

from binders import VARIANTS
from compare_short import BINDER_AXES
from extract_adapter import write_case
from extract_cross import save_rounding
from point_reference import root


def extract(run, out):
    if (run / "job.log").read_text().splitlines()[-1] != "exit=0":
        raise ValueError("unfinished binder reference")
    out.mkdir(parents=True, exist_ok=True)
    for tag, (directory, width) in VARIANTS.items():
        base = root / "sample_inputs/clathrin_pioneer" / directory
        original = (base / "parms.inp").read_text().splitlines()
        first = 16 + max(0, width - 1)
        tests = dict(fcho=2, bridge=3)
        cases = ["far", "population", "wall", "capture", "escape", "fcho_far"]
        if width:
            tests.update(eps=4, pole=width+2)
            tests.update({f"choice{i}": 4+i for i in range(1, width-2)})
            cases.append("eps_far")
        cases.extend(f"{op}_{mode}" for op in tests for mode in ("held", "cycle"))
        for case in cases:
            source = run / f"{tag}_{case}"
            counts = write_case(source, out, base, original, b"Time (s),ap2Mem,f2Mem,f2f,leg\n")
            save_rounding(source, out, source.name, BINDER_AXES)
            if case.endswith(("_held", "_cycle")):
                op, mode = case.split("_")
                events = [row[first + tests[op]] for row in counts]
                wanted = [0, 1]*5+[0] if mode == "cycle" else [0]+[1]*10
                if events != wanted or any(sum(r[first:]) != n for r, n in zip(counts, wanted)):
                    raise ValueError(f"incorrect events in {source.name}: {events}")
            elif case.endswith("far") and any(sum(r[first:]) for r in counts):
                raise ValueError(f"unexpected contacts in {source.name}")
            elif case == "capture" and counts[-1][first:first+2] != [1, 1]:
                raise ValueError(f"missing concurrent anchors in {source.name}")
            elif case == "escape":
                for column in zip(*(r[first:first+2] for r in counts)):
                    if 1 not in column or column[-1] != 0:
                        raise ValueError(f"missing release in {source.name}")


if __name__ == "__main__":
    extract(*map(Path, sys.argv[1:]))
