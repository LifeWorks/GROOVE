"""Trace the two changes in native worker checkpoints at adjacent revisions."""
import csv
from hashlib import sha256
from itertools import product
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED

import population_rates as rates
from site_switch import root

columns = {
    "native": "restart.rsdat",
    "generator": "rng_state",
    "counts": "copy_numbers_time.dat",
    "observations": "observables_time.dat",
    "events": "event_counters_time.dat",
    "trajectory": "trajectory.xyz",
    "xyz": "final_coords.xyz",
}
phases = ("first", "middle", "cut", "later", "full")


def store(bundle, data):
    key = sha256(data).hexdigest()
    try:
        previous = bundle.read(key)
    except KeyError:
        bundle.writestr(ZipInfo(key), data, compress_type=ZIP_DEFLATED)
    else:
        assert previous == data
    return key


def record(out, bundle, tag, shape, mode, seed, schedule):
    width = 7 if seed == 123 else 3
    ordered = int(mode == "both")
    rates.geometry, rates.labelled = shape, "all"
    rates.rust = root / tag / "cargo/debug/nerdss-rs"
    rates.root = root / tag / shape
    rates.root.mkdir(exist_ok=True)
    outcome = rates.run(width, ordered, mode, seed, schedule)
    base = rates.root / f"{width}-{ordered}-{mode}-{seed}-{schedule}"
    for phase in phases:
        d = base / phase
        values = [store(bundle, (d / path).read_bytes()) for path in columns.values()]
        if phase == "full":
            assert values[0] == outcome[-3]
        out.writerow([tag, shape, mode, seed, schedule, phase, *values])


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    with (root / "rate_history.tsv").open("w") as f, ZipFile(root / "states.zip", "x") as z:
        writer = csv.writer(f, delimiter="\t", lineterminator="\n")
        writer.writerow(["solver", "shape", "mode", "seed", "schedule", "phase", *columns])
        for solver in ("initial", "shifted", "prior", "history", "candidate"):
            for key in product(("box", "sphere"), ("loss", "both"), (17, 123),
                               ("retune", "reopen", "released")):
                print(solver, *key, flush=True)
                record(writer, z, solver, *key)
                f.flush()
