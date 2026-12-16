"""Require observed capture, chain and release events before saving traces."""
from pathlib import Path
import sys

from explicit_plane import BASE, FILES
from extract_adapter import write_case


def extract(run, out):
    if (run / "job.log").read_text().splitlines()[-1] != "exit=0":
        raise ValueError("unfinished explicit surface reference")
    out.mkdir(parents=True, exist_ok=True)
    tests = {"plane": 9, "arm1": 10, "arm2": 11, "arm3": 12, "chain": 10,
             "pair11": 16, "pair12": 13}
    cases = ["random", "far", "wall", "double", "survive"]
    cases += [f"{op}_{mode}" for op in tests for mode in ("held", "cycle")]
    for tag, name in FILES.items():
        original = (BASE / name).read_text().splitlines()
        for case in cases:
            src = run / f"{tag}_{case}"
            counts = write_case(src, out, BASE, original, b"Time (s),leg\n")
            op = case.split("_")[0]
            if op in tests:
                first = 2 if op == "chain" else 1
                wanted = [int(i >= first and (case.endswith("held") or (i-first)%2 == 0))
                          for i in range(11)]
                if [r[tests[op]] for r in counts] != wanted:
                    raise ValueError(f"missing events in {src.name}")
            if op in ("chain", "survive") and [r[9] for r in counts] != [0]+[1]*10:
                raise ValueError(f"lost planar attachment in {src.name}")
            if case == "survive" and any(sum(r[10:]) for r in counts):
                raise ValueError("unexpected secondary attachment")


if __name__ == "__main__":
    extract(*map(Path, sys.argv[1:]))
