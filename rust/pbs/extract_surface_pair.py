"""Check surface-pair reference paths before storing a portable regression."""
from pathlib import Path
import sys

from assembly_reference import extract_case
from compare_short import expected
from point_reference import root


def extract(run, out):
    if (run / "job.log").read_text().splitlines()[-1] != "exit=0":
        raise ValueError("unfinished surface reference")
    folder = root / "sample_inputs/clathrin_pioneer/ffl"
    out.mkdir(parents=True, exist_ok=True)
    cases = ["population", "far", "near", "contact", "cycle", "capture",
             "escape", "two", "crowded", "soluble"]
    if (run / "planar").is_dir():
        cases.append("planar")
    for case in cases:
        data = extract_case(run, None, out, folder, case)
        if case == "two":
            xyz = expected("trajectory.xyz", (data / "trajectory.xyz").read_bytes())
            (out / "two-last.xyz").write_bytes(b"".join(xyz[-12:]))
        name = "observables_time.dat"
        rows = expected(name, (data / name).read_bytes())
        if rows[0] != b"Time (s),ff,fp\n":
            raise ValueError(f"unexpected observable columns in {case}")
        (out / f"{case}-observables.txt").write_bytes(b"".join(rows))
        population = 13 if case == "population" else 2
        trace = (out / f"{case}.trace").read_text().splitlines()
        for i, row in enumerate(trace[1:]):
            time, *counts = row.split()[2].split(",")
            m, a, b, c, d, anchors, pairs = map(int, counts)
            if not (m + anchors == 10000 and a + anchors == b + 2*pairs == c == d == population):
                raise ValueError(f"unbalanced {case} step {i}")
            if i and rows[i] != f"{time},{pairs},{anchors}\n".encode():
                raise ValueError(f"incorrect observables {case} step {i}")
            bound = {"escape": i % 2, "capture": int(i > 0), "two": 2 * int(i > 0),
                     "soluble": int(i >= 2), "crowded": int(i >= 6), "planar": 2 * int(i > 0)}
            linked = {"contact": int(i > 0), "cycle": i % 2, "planar": int(i >= 2)}
            if (anchors, pairs) != (bound.get(case, 0), linked.get(case, 0)):
                raise ValueError(f"unexpected {case} step {i} occupancy")


if __name__ == "__main__":
    extract(*map(Path, sys.argv[1:]))
