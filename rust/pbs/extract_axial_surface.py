"""Check the shared carrier, collinear sites and all association labels."""
from pathlib import Path
import sys

from assembly_reference import extract_case
from compare_short import expected
from point_reference import root


def extract(run, out):
    if (run / "job.log").read_text().splitlines()[-1] != "exit=0":
        raise ValueError("unfinished axial reference")
    folder = root / "sample_inputs/clathrin_pioneer/fela"
    out.mkdir(parents=True, exist_ok=True)
    transfers = {"probe0_2": 10, "probe0_4": 9, "probe2_1": 10, "probe2_2": 9,
                 "probe2_4": 6, "probe4_2": 10, "probe4_4": 9}
    probes = [f"probe{i}_{dt}" for i in range(5) for dt in (1, 2, 4)]
    for case in ("population", "far", "near", "anchor_bound", "anchor_cycle",
                 "bridge_bound", "bridge_cycle", "escape", "shared", "shared_escape",
                 "carry1", "carry2", "carry4", *probes):
        data = extract_case(run, None, out, folder, case)
        if case in ("carry4", "probe1_1") or case.startswith("probe2_"):
            xyz = expected("trajectory.xyz", (data / "trajectory.xyz").read_bytes())
            stem, step = {"carry4": ("carry4", 7), "probe1_1": ("probe1", 6)}.get(case, (case, 1))
            frame = b"".join(xyz[17*step:17*(step+1)])
            file = out / f"{stem}-{step}.xyz"
            file.write_bytes(frame)
        name = "observables_time.dat"
        rows = expected(name, (data / name).read_bytes())
        if rows[0] != b"Time (s),ae,ap,ee,ef,ff,fp,tt\n":
            raise ValueError(f"observable columns in {case}")
        (out / f"{case}-observables.txt").write_bytes(b"".join(rows))
        trace = (out / f"{case}.trace").read_text().splitlines()
        first, second, axial = (13, 28, 59) if case == "population" else (1, 1, 1)
        capacity = {"2": 6000, "4": 4000}.get(case[-1], 10000)
        for i, row in enumerate(trace[1:]):
            time, *counts = row.split()[2].split(",")
            m, a, b, c, d, e, f, g, h, j, u, v, w, fp, ff, ee, tt, ef, ap, ae = map(int, counts)
            if not (m+fp+ap == capacity and a+fp == b+2*ff == c == d+ef == first
                    and e+2*ee == f+tt == g+ef == h+ae == j+tt == second
                    and u+ap == v == w+ae == axial):
                raise ValueError(f"unbalanced {case} step {i}")
            if i and rows[i] != f"{time},{ae},{ap},{ee},{ef},{ff},{fp},{tt}\n".encode():
                raise ValueError(f"incorrect observables {case} step {i}")
            primary = {"shared": int(i > 0), "shared_escape": i % 2}.get(case, 0)
            anchor = {"shared": int(i > 0), "shared_escape": (i % 2) * (i < 7),
                      "anchor_bound": int(i >= 2), "anchor_cycle": int(i >= 2),
                      "escape": int(i > 0 and i % 2 == 0)}.get(case, int(i >= transfers.get(case, 11)))
            partner = i % 2 if case == "bridge_cycle" else int(i > 0 and case.startswith(
                ("carry", "probe", "bridge_bound")))
            if (fp, ff, ee, tt, ef, ap, ae) != (primary, 0, 0, 0, 0, anchor, partner):
                raise ValueError(f"unexpected {case} step {i} occupancy")


if __name__ == "__main__":
    extract(*map(Path, sys.argv[1:]))
