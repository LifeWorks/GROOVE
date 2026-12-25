"""Deterministic workers with concurrent planar and compartment events."""
import csv
import itertools
import os
from pathlib import Path
import shutil
import sys

from point_workers import launcher, restart


CYCLE_OUTPUTS = ["copy_numbers_time.dat", "observables_time.dat", "trajectory.xyz", "final_coords.xyz", "rng_state"]


def cases(group):
    if group == "plane_multi":
        for first, case, label, seed in itertools.product(
                ("syn", "alt"), ("dual", "contest", "adapter"), ("distinct", "bond"), ("123", "17")):
            yield first, case, label, seed, "slow" if seed == "123" else "stop"
    elif group == "plane_initial":
        os.environ["PLANE_EDIT"] = "slow"
        from plane_initial import orders, joined
        converge = os.environ.get("PLANE_JOIN", "0") == "1"
        alignments = ("first", "both") if converge else ("initial",)
        for order, label, seed, alignment in itertools.product(
                joined if converge else orders, ("distinct", "shared", "silent"), ("123", "17"), alignments):
            yield alignment, order, label, seed, "slow" if seed == "123" else "stop"
    elif group == "plane_routes":
        for name, branch, order, label, seed in itertools.product(
                ("syn", "alt"), ("via", "shortcut"), ("first", "last"),
                ("distinct", "shared", "silent"), ("123", "17", "832")):
            yield name, branch+"-"+order, label, seed, "slow" if seed == "123" else "stop"
    elif group == "plane_cycle":
        for name, gap, label, seed in itertools.product(
                ("syn", "alt"), ("1.005", "1.5"), ("distinct", "shared", "silent"), ("123", "17", "832")):
            yield name, gap, label, seed, "slow" if seed == "123" else "stop"
    elif group == "passages":
        for case, seed, mode in itertools.product(("close", "cross"), ("123", "17", "832"), ("stop", "slow")):
            yield "partners", case, "BI-AO", seed, mode
    else:
        raise ValueError(group)


def prepare(folder, params):
    name, case, label, seed, mode = params
    if name == "partners":
        shutil.copytree("rust/tests/fixtures/compartment/partners", folder)
        shutil.copy(folder / (case+".txt"), folder / "coords")
        if mode == "slow":
            text = (folder / "stop.add").read_text().replace("= 0", "= 1")
            (folder / "slow.add").write_text(text)
        return [mode+".add", "open.add", "release.add"], 3
    # Keep each seed's intermediate rate fixed across all plane cases.
    os.environ["PLANE_EDIT"] = mode
    import explicit_rates
    import plane_multi
    explicit_rates.stop = mode
    if os.environ["POINT_SET"] == "plane_cycle":
        from plane_cascade import cycle, prepare_cascade
        assert cycle
        prepare_cascade(folder, name, label, seed, case)
    elif os.environ["POINT_SET"] == "plane_routes":
        from plane_routes_runs import prepare as prepare_route
        branch, order = case.split("-")
        prepare_route(folder, name, label, branch, order, seed)
    elif name in ("initial", "first", "both"):
        from plane_initial import setup
        setup(folder, case, label, seed, join=None if name == "initial" else name)
    else:
        plane_multi.contacts(folder, name, case, label, seed)
    return ["middle", "active"], 1


def compare(work, params):
    folder = work / "-".join(params)
    edits, cut = prepare(folder, params)
    start = ["-s", params[3], "-c", "coords"]
    launch, records, files = launcher(work, params, folder, edits, ["--serial-neighbors"])
    current = launch("parent", "serial", start, 1, [])
    moved = launch("origin", "mpi", start, 1, [], "parent")
    current = launch("hold", "serial", current, 1, edits[:1])
    moved = launch("first", "rayon", moved, 1, edits[:1], "hold")
    if cut > 1:
        current = launch("middle", "serial", current, cut, edits[:1])
        moved = launch("between", "hybrid", moved, cut, edits[:1], "middle")
    current = launch("ready", "serial", current, cut, export=True)
    moved = launch("edited", "local", moved, cut, reference="ready", export=True)
    launch("direct", "serial", current, 10)
    for engine in ("rayon", "mpi", "local", "hybrid"):
        launch("full_"+engine, engine, moved, 10, reference="direct")
    launch("split", "serial", current, 5)
    saved = launch("cut", "hybrid", moved, 5, reference="split")
    launch("tail", "serial", saved, 10)
    for engine in ("threaded", "local"):
        launch("tail_"+engine, engine, saved, 10, reference="tail")
    assert files["direct"][restart] == files["tail"][restart]
    serial = ["--import-cpp", "edited/restart.dat", "--cpp-rng", "edited/rng_state"]
    launch("imported", "serial", serial, 10)
    launch("return", "hybrid", serial, 10, reference="imported")
    for key in ("rng_state", "final_coords.xyz", "trajectory.xyz",
                "copy_numbers_time.dat", "observables_time.dat"):
        assert files["direct"][key] == files["imported"][key], (folder, key)
    if os.environ["POINT_SET"] in ("plane_cycle", "plane_routes"):
        for row in records:
            row.extend(files[row[5]].get(name, "-") for name in CYCLE_OUTPUTS)
    return records


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 2:
        raise SystemExit("usage: multi_workers.py RUN")
    root = Path(sys.argv[1])
    with (root / "multi_workers.tsv").open("w") as f:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        out.writerow(("first case label seed mode part engine ranks threads local step changes "
                      "reference files full_sha256 restart_sha256 contests population_edits").split() +
                     (CYCLE_OUTPUTS if os.environ["POINT_SET"] in ("plane_cycle", "plane_routes") else []))
        for case in cases(os.environ["POINT_SET"]):
            print(*case, flush=True)
            out.writerows(compare(root, case))
            f.flush()
