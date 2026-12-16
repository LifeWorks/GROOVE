"""Extract reordered surface traces and check conserved particle counts."""
from pathlib import Path
import sys


def extract(run, out):
    if (run / "job.log").read_text().splitlines()[-1] != "exit=0":
        raise ValueError("unfinished reference")
    out.mkdir(exist_ok=True, parents=True)
    for mode in ("capture", "escape", "paircycle"):
        canonical = run / f"none-{mode}"
        for mask in ("none", "A", "B", "AB"):
            name = f"{mask}-{mode}"
            src = run / name
            for item in ("short.inp", "start.txt", "DATA/bound_pair_time.dat",
                         "DATA/event_counters_time.dat", *(f"RESTARTS/rng_state{i}" for i in range(1, 11))):
                if (canonical / item).read_bytes() != (src / item).read_bytes():
                    raise ValueError(f"{name} differs on {item}")
            rows = (src / "cpp.trace").read_text().splitlines()
            if len(rows) != 12:
                raise ValueError(f"incomplete trace for {name}")
            for row in rows[1:]:
                m, a, x, b, y, bm, ab, am = map(int, row.split()[2].split(",")[1:])
                if "A" in mask:
                    a, x = x, a
                if "B" in mask:
                    b, y = y, b
                if (a + ab, x + am, b + ab, y + bm) != (1, 1, 1, 1):
                    raise ValueError(f"invalid copy balance for {name}")
                if m + am + bm != (3755 if mode == "paircycle" else 11900):
                    raise ValueError(f"invalid reservoir balance for {name}")
            (out / f"{name}.trace").write_bytes((src / "cpp.trace").read_bytes())
        (out / f"{mode}.inp").write_text("".join(
            line.rstrip() + "\n" for line in (canonical / "short.inp").read_text().splitlines()))


if __name__ == "__main__":
    extract(*map(Path, sys.argv[1:]))
