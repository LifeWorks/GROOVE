"""Compare complete ten-step serial tables, excluding only a duplicate last frame."""
from pathlib import Path
import sys

TABLES = ("trajectory.xyz", "copy_numbers_time.dat", "bound_pair_time.dat",
          "observables_time.dat", "event_counters_time.dat")


def expected(name, data):
    rows = data.splitlines(keepends=True)
    if name == "observables_time.dat" and not rows:
        return []
    if name == "trajectory.xyz":
        width = int(rows[0]) + 2
        valid = len(rows) == 12 * width
    elif name == "event_counters_time.dat":
        samples = [i for i, row in enumerate(rows) if row.startswith(b"time (s):")]
        if len(samples) != 12:
            raise ValueError("missing event sample")
        width = len(rows) - samples[-1]
        valid = samples[-1] - samples[-2] == width
    else:
        width = 1
        valid = len(rows) == 13
    if not valid or rows[-width:] != rows[-2*width:-width]:
        raise ValueError(f"invalid serial endpoint in {name}")
    return rows[:-width]


def differences(source, out):
    for name in TABLES:
        a = expected(name, (source / "DATA" / name).read_bytes())
        b = (out / name).read_bytes().splitlines(keepends=True)
        if a != b:
            line = next((i for i, (x, y) in enumerate(zip(a, b), 1) if x != y), min(len(a), len(b))+1)
            yield name, line
    for step in range(1, 11):
        path = f"RESTARTS/rng_state{step}"
        if (source / path).read_bytes() != (out / path).read_bytes():
            yield "rng", step


if __name__ == "__main__":
    failures = list(differences(*map(Path, sys.argv[1:])))
    if failures:
        raise SystemExit(f"{sys.argv[2]} mismatches {failures}")
