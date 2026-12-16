"""Validate the mixed rigid surface network traces before exporting fixtures."""
from pathlib import Path
import sys

from assembly_reference import extract_case
from compare_short import expected
from point_reference import root


def extract(run, out):
    if (run / "job.log").read_text().splitlines()[-1] != "exit=0":
        raise ValueError("unfinished network reference")
    folder = root / "sample_inputs/clathrin_pioneer/fel"
    out.mkdir(parents=True, exist_ok=True)
    full = ("population", "alternate")
    four = ("separate", "gated", "closure", "chain")
    for case in (*full, "far", "near", "near_self", "self_bound", "self_cycle", "cross_bound",
                 "cross_cycle", "capture", "loop", "indirect20", "indirect30", "indirect40",
                 "carry", *four):
        template = folder.parent if case == "alternate" else folder
        data = extract_case(run, None, out, template, case)
        if case in ("carry", "closure", "chain"):
            xyz = expected("trajectory.xyz", (data / "trajectory.xyz").read_bytes())
            if case == "carry":
                (out / "carry-8.xyz").write_bytes(b"".join(xyz[8*19:9*19]))
            elif case == "closure":
                (out / "closure-last.xyz").write_bytes(b"".join(xyz[-31:]))
            elif b"".join(xyz[-31:]) != (out / "closure-last.xyz").read_bytes():
                raise ValueError("different terminal loop frame")
        name = "observables_time.dat"
        rows = expected(name, (data / name).read_bytes())
        if rows[0] != b"Time (s),ee,ef,ff,fp,tt\n":
            raise ValueError(f"observable columns in {case}")
        (out / f"{case}-observables.txt").write_bytes(b"".join(rows))
        trace = (out / f"{case}.trace").read_text().splitlines()
        for i, row in enumerate(trace[1:]):
            time, *counts = row.split()[2].split(",")
            m, a, b, c, d, e, f, g, h, j, fp, ff, ee, tt, ef = map(int, counts)
            capacity = 6000 if case == "carry" else 10000
            if not (m+fp == capacity and a+fp == b+2*ff == c == d+ef == (13 if case in full else 1)
                    and e+2*ee == f+tt == g+ef == h == j+tt == (28 if case in full else 4 if case in four else 2)):
                raise ValueError(f"unbalanced {case} step {i}")
            if i and rows[i] != f"{time},{ee},{ef},{ff},{fp},{tt}\n".encode():
                raise ValueError(f"incorrect observables {case} step {i}")
            anchor = int(case == "capture" and i > 0 or case == "carry" and i >= 6)
            same = 2 if case in four else int(case in ("loop", "self_bound", "self_cycle"))
            cross = int(case.startswith(("cross_", "indirect")) or case == "carry")
            active = i % 2 if case.endswith("_cycle") else int(i > 0)
            gated = min(2, max(0, i-1)) if case in ("closure", "chain") else 0
            if (fp, ff, ee, tt, ef) != (anchor, 0, same*active, gated, cross*active):
                raise ValueError(f"unexpected {case} step {i} occupancy")


if __name__ == "__main__":
    extract(*map(Path, sys.argv[1:]))
