"""Check serial rate updates and retain complete suffix hashes for small tests."""
from pathlib import Path
import sys

from extract import digest


def history(path):
    # The first explicit particle owns the unique encounter in these runs.
    data = path.read_bytes().split(b"#All Molecules and coordinates", 1)[1].splitlines()
    partner, mine, other, weight, survival, distance = data[11:17]
    if not all(line.split()[0] == b"1" for line in data[11:17]):
        raise ValueError(f"missing free encounter at {path}")
    if partner.split()[1] != b"1" or mine.split()[1] != b"0" or other.split()[1] != b"0":
        raise ValueError(f"wrong previous endpoint at {path}")
    return " ".join(row.split()[1].decode() for row in (weight, survival, distance))


def extract(job, out):
    if (job / "job.log").read_text().splitlines()[-1] != "exit=0":
        raise ValueError("incomplete job")
    out.mkdir(parents=True, exist_ok=True)
    for kind in ("pair", "symmetric"):
        for mode in ("release", "history"):
            key = f"{kind}-{mode}"
            before, after = [job / key / stage for stage in ("before", "after")]
            data = after / "DATA"
            if (before / "RESTARTS/rng_state1").read_bytes() != (after / "rng_state").read_bytes():
                raise ValueError(f"stream changed at restart for {key}")
            if b"updated with a new rate" not in (after / "cpp.log").read_bytes():
                raise ValueError(f"missing serial rate update for {key}")
            for path, suffix in [(before / "base.inp", "inp"), (after / "rates.inp", "add")]:
                (out / f"{key}.{suffix}").write_bytes(path.read_bytes())
            lines = []
            for file in ("trajectory.xyz", "copy_numbers_time.dat", "bound_pair_time.dat",
                         "event_counters_time.dat"):
                rows = (data / file).read_bytes().splitlines(keepends=True)
                if file == "trajectory.xyz":
                    # Rust includes the restored frame. C++ begins with the next step.
                    initial = (before / "DATA" / file).read_bytes().splitlines(keepends=True)
                    if len(rows) != 60 or rows[1].strip() != b"iteration: 2":
                        raise ValueError(f"unexpected XYZ range for {key}")
                    rows = initial[6:12] + rows
                    width = 6
                elif file == "event_counters_time.dat":
                    width = 2 if mode == "release" else 1
                else:
                    width = 1
                    if len(rows) != 12:
                        raise ValueError(f"missing samples for {key}")
                    if file == "copy_numbers_time.dat":
                        for step, row in enumerate(rows[1:-1], 1):
                            if int(row.split(b",")[-1]) != (step % 2 if mode == "release" else 0):
                                raise ValueError(f"unexpected occupancy {key} step {step}")
                if rows[-width:] != rows[-2*width:-width]:
                    raise ValueError(f"missing duplicate endpoint for {file}")
                lines.append(f"{file} {digest(b''.join(rows[:-width]))}")
            for step in range(2, 11):
                path = f"RESTARTS/rng_state{step}"
                state = (after / path).read_bytes()
                if len(state) != 5000:
                    raise ValueError(f"invalid stream at {step}")
                lines.append(f"{path} {digest(state)}")
            (out / f"{key}.hashes").write_text("\n".join(lines) + "\n")
            if mode == "history":
                values = history(after / "RESTARTS/restart2.dat")
                (out / f"{key}.previous").write_text(values + "\n")


if __name__ == "__main__":
    extract(*map(Path, sys.argv[1:]))
