"""Restart existing point birth and removal rules across deterministic engines."""
import csv
from itertools import product
import os
from pathlib import Path
import sys

from point_inputs import prepare
from point_workers import launcher, restart


def inputs(folder, shape, case, schedule):
    prepare(folder, case, "rate-first", sphere=shape == "sphere", dynamic=True)
    model = folder / "model.inp"
    text = model.read_text()
    parent = "A(a)" if case == "parent" else "A(a!*).R(r!*)"
    birth = f"{parent} -> {parent} + RNA(a)"
    assert birth in text
    text = text.replace("end reactions", """    creationRadius = 2.5
    observeLabel = made
    RNA(a) -> NULL
    rate = 0
    observeLabel = lost
end reactions""")
    model.write_text(text)
    mix = schedule == "mix"
    rates = ((5e4, 1e5), (2e5, 3e4)) if mix else ((0, 1e9), (1e9, 0))
    for i, (on, off) in enumerate(rates):
        rows = [f"{birth}\nrate = {on}", f"RNA(a) -> NULL\nrate = {off}"]
        if i:
            rows.reverse()
        if mix:
            rows.append("A(a) + R(r) <-> A(a!1).R(r!1)\nonRate3Dka = 1e9\noffRatekb = "+("1e9" if i else "0"))
        (folder / f"rate{i}").write_text("start reactions\n"+"\n".join(rows)+"\nend reactions\n")
    return ["rate0", "c.inp", "d.inp", "rate1"] if schedule == "add" else ["rate0", "rate1"]


def run(root, key):
    shape, case, seed, schedule = key
    folder = root / "-".join(map(str, key))
    edits = inputs(folder, shape, case, schedule)
    half = len(edits)//2
    launch, records, files = launcher(root, key, folder, edits, ["--serial-neighbors"])
    fresh = ["-s", str(seed), "-c", "contact.txt"]
    base = launch("base", "serial", fresh, 3, [], export=True)
    moved = launch("initial", "mpi", fresh, 3, [], "base", export=True)
    mid = launch("mid", "serial", base, 5, edits[:half], export=True)
    staged = moved
    for i, engine in enumerate(("rayon", "local", "mpi", "hybrid")[:len(edits)]):
        if i == half:
            staged = launch("between", "hybrid", staged, 5, edits[:half], "mid", export=True)
            base = mid
        name = "edit"+str(i)
        step = 3 if i < half else 5
        base = launch(name, "serial", base, step, edits[:i+1], export=True)
        staged = launch("stage"+str(i), engine, staged, step, edits[:i+1], name, export=True)
    launch("direct", "serial", mid, 10)
    for engine in ("rayon", "mpi", "local", "hybrid"):
        launch("full_"+engine, engine, staged, 10, reference="direct")
    launch("later", "serial", base, 7, export=True)
    split = launch("cut", "local", staged, 7, reference="later", export=True)
    launch("tail", "serial", split, 10)
    launch("tail_threaded", "threaded", split, 10, reference="tail")
    assert files["tail"][restart] == files["direct"][restart]
    for label, source, end, count, ref in (
        ("before", "base", 5, half, "mid"),
        ("incoming", "mid", 10, len(edits), "direct"),
        ("marked", "stage"+str(len(edits)-1), 10, len(edits), "direct"),
        ("restored", "cut", 10, len(edits), "tail"),
    ):
        serial = ["--import-cpp", source+"/restart.dat", "--cpp-rng", source+"/rng_state"]
        launch(label, "serial", serial, end, edits[:count])
        launch(label+"_hybrid", "hybrid", serial, end, edits[:count], label)
        for name in ("rng_state", "final_coords.xyz", "trajectory.xyz", "copy_numbers_time.dat", "observables_time.dat"):
            assert files[label][name] == files[ref][name], (key, label, ref, name)
    return records


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 2:
        raise SystemExit("point_population_rates.py PBS_ROOT")
    work = Path(sys.argv[1])
    geometry = os.environ["POINT_SET"].removeprefix("population_")
    assert geometry in ("box", "sphere")
    with (work / "workers.tsv").open("w") as f:
        writer = csv.writer(f, delimiter="\t", lineterminator="\n")
        writer.writerow(("shape case seed schedule part engine ranks threads local step changes reference "
                         "files full_sha256 restart_sha256 contests population_edits").split())
        for scenario in product((geometry,), ("parent", "bound_parent"), (1, 2, 17, 123), ("pause", "mix", "add")):
            print(*scenario, flush=True)
            writer.writerows(run(work, scenario))
            f.flush()
