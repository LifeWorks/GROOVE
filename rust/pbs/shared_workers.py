"""Deterministic worker handoffs across serial point compaction and release."""
import csv
import os
from pathlib import Path
import sys
from point_workers import launcher, restart
from shared_points import prepare


def run(work, shape, action, order, mode, contact, seed):
    scenario = (shape, action, order, mode, contact, seed)
    folder = work / "-".join(map(str, scenario))
    prepare(folder, action, shape, order, "E" if mode == "sink" else mode, contact)
    if mode == "sink":
        file = folder / "model.inp"
        before = file.read_text()
        assert before.count("    rate = 0\n") == 1
        file.write_text(before.replace("    rate = 0\n", "    rate = 1e9\n"))
    launch, records, files = launcher(work, scenario, folder, [], ["--serial-neighbors"])
    inputs = ["-s", str(seed), "-c", "coords"]
    launch("direct", "serial", inputs, 10, export=True)
    for engine in ("rayon", "mpi", "local", "hybrid"):
        launch(engine, engine, inputs, 10, reference="direct", export=True)
    launch("early", "serial", inputs, 1)
    prefix = launch("incoming", "hybrid", inputs, 1, reference="early")
    launch("cut", "serial", prefix, 2, export=True)
    saved = launch("owned", "local", prefix, 2, reference="cut", export=True)
    layout = (folder / "owned" / restart).read_text().split()[1]
    if mode == "sink" or (action == "remove" and mode in ("E", "F")):
        assert layout == "47", (scenario, layout)
    launch("tail", "serial", saved, 10, export=True)
    for engine in ("threaded", "hybrid"):
        launch("tail_" + engine, engine, saved, 10, reference="tail", export=True)
    incoming = ["--import-cpp", "owned/restart.dat", "--cpp-rng", "owned/rng_state"]
    launch("read", "serial", incoming, 10, reference="tail", export=True)
    launch("back", "hybrid", incoming, 10, reference="tail", export=True)
    assert files["direct"][restart] == files["tail"][restart], scenario
    for engine, ranks in (("local", 4), ("hybrid", 2)):
        rows = [line.split() for line in (folder / (engine + ".log")).read_text().splitlines()
                if line.startswith("population_edits ")]
        assert len(rows) == (10 if action == "remove" else 0), (scenario, engine, rows)
        for step, row in enumerate(rows, start=1):
            assert list(map(int, row[1:4])) == [step, 1 + (step - 1) % (ranks - 1), 0], row
            if mode != "free":
                assert int(row[4]) == int(mode == "sink" and step == 1), row
    return [r + [layout] for r in records]


def main(work, shape):
    with (work / "workers.tsv").open("w") as f:
        writer = csv.writer(f, delimiter="\t", lineterminator="\n")
        writer.writerow(("shape action order mode contact seed part engine ranks threads local step edits "
                         "reference files full_sha256 restart_sha256 contests population_edits layout_at_2").split())
        for order in range(3):
            for case in (("remove", "sink", "both", 17), ("remove", "E", "E", 123),
                         ("remove", "F", "F", 123), ("remove", "mixed", "both", 17),
                         ("remove", "free", "both", 832), ("change", "mixed", "both", 17),
                         ("change", "free", "both", 832)):
                rows = run(work, shape, case[0], order, *case[1:])
                writer.writerows(rows)
                f.flush()
                print(shape, order, *case, len(rows), rows[0][-1])


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 2 or os.environ["POINT_SET"] not in ("shared_box", "shared_sphere"):
        raise SystemExit("use shared_workers.py WORK with POINT_SET=shared_box or shared_sphere")
    main(Path(sys.argv[1]), os.environ["POINT_SET"].split("_")[1])
