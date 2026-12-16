"""Copy small state/stream pairs from a successful point_reference.pbs or sphere_pair.pbs run."""
from pathlib import Path


def extract(run, dest, sphere=False):
    models = Path(__file__).resolve().parents[1] / "tests/fixtures/network"
    if (run / "job.log").read_text().splitlines()[-1] != "exit=0":
        raise ValueError("incomplete serial run")
    samples = [
        ("history", 3), ("dual", 1), ("self", 3), ("partial", 5),
        ("compete", 1), ("reverse", 2), ("spectator", 3), ("partial", 3),
    ]
    if sphere:
        models = models.with_name("sphere_pair")
        samples = [(name, 3) for name in ("random", "ordinary", "bound", "cycle", "edge", "many")]
    dest.mkdir(parents=True, exist_ok=True)
    for name, step in samples:
        case = run / name
        if (case / "cpp.trace").read_bytes() != (models / f"{name}.trace").read_bytes():
            raise ValueError(f"unexpected serial trace for {name}")
        stem = case / "RESTARTS"
        state = (stem / f"restart{step}.dat").read_bytes()
        rng = (stem / f"rng_state{step}").read_bytes()
        if f"currItr = {step}".encode() not in state.splitlines() or len(rng) != 5000:
            raise ValueError(f"bad checkpoint for {name} at {step}")
        (dest / f"{name}-{step}.txt").write_bytes(state)
        (dest / f"{name}-{step}.bin").write_bytes(rng)


if __name__ == "__main__":
    import argparse

    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("run", type=Path)
    parser.add_argument("dest", type=Path)
    parser.add_argument("--sphere", action="store_true")
    extract(**vars(parser.parse_args()))
