"""Append two partners across engine changes and serial-order compaction."""
import csv
from itertools import product
import os
from pathlib import Path
import sys

from point_workers import launcher, restart
from partner_add import MODES, prepare, trace


def run(work, scenario):
    shape, action, order, mode, seed = scenario
    folder = work / "-".join(map(str, scenario))
    edits = prepare(folder, action, shape, order, mode, "crowded")
    launch, rows, files = launcher(work, scenario, folder, edits, ["--serial-neighbors"])
    fresh = ["-s", str(seed), "-c", "coords"]
    base = launch("base", "serial", fresh, 1, [], export=True)
    start = launch("initial", "mpi", fresh, 1, [], "base", export=True)
    launch("prefix_one", "serial", base, 1, edits[:1], export=True)
    a = launch("stage", "rayon", start, 1, edits[:1], "prefix_one", export=True)
    keep = launch("keep", "serial", base, 3, edits[:2], export=True)
    b = launch("held", "hybrid", a, 3, edits[:2], "keep", export=True)
    active = launch("active", "serial", keep, 5, edits[:3], export=True)
    c = launch("release_step", "local", b, 5, edits[:3], "active", export=True)
    launch("direct", "serial", active, 10, export=True)
    launch("prefix_two", "serial", active, 5, export=True)
    d = launch("paired", "mpi", c, 5, reference="prefix_two", export=True)
    for engine in ("local", "hybrid", "rayon"):
        launch("full_" + engine, engine, d, 10, reference="direct", export=True)
    launch("later", "serial", d, 7, export=True)
    split = launch("cut", "local", d, 7, reference="later", export=True)
    launch("tail", "serial", split, 10, export=True)
    launch("thread", "threaded", split, 10, reference="tail", export=True)
    assert files["direct"][restart] == files["tail"][restart]
    for source, count, end, ref in (("base", 2, 3, "keep"), ("active", 4, 10, "direct"),
                                    ("paired", 4, 10, "direct"), ("cut", 4, 10, "tail")):
        incoming = ["--import-cpp", source+"/restart.dat", "--cpp-rng", source+"/rng_state"]
        label = "read_" + source
        launch(label, "serial", incoming, end, edits[:count], export=True)
        launch("return_" + source, "hybrid", incoming, end, edits[:count], label, export=True)
        for name in ("rng_state", "final_coords.xyz", "trajectory.xyz", "copy_numbers_time.dat", "observables_time.dat"):
            assert files[label][name] == files[ref][name], (scenario, label, ref, name)
    path = trace(folder/"active", action) + trace(folder/"direct", action)[1:]
    assert path.startswith("E") and path.endswith("X")
    assert path[path.index("X")-1] == ("." if mode == "free" else mode)
    assert (folder/"direct"/restart).read_text().startswith("NERDSS-RS 47 ") == (action == "remove")
    return [r + [path] for r in rows]


def main(work, shape):
    with (work/"workers.tsv").open("w") as f:
        writer = csv.writer(f, delimiter="\t", lineterminator="\n")
        writer.writerow(("shape action order mode seed part engine ranks threads local step edits reference "
                         "files full_sha256 restart_sha256 contests population_edits trace").split())
        for key in product((shape,), ("change", "remove"), ("add", "rate"), MODES, (1, 832)):
            rows = run(work, key)
            writer.writerows(rows)
            print(*key, len(rows), rows[-1][-1])
            f.flush()


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 2 or os.environ["POINT_SET"] not in ("added_box", "added_sphere"):
        raise SystemExit("use added_workers.py WORK with POINT_SET=added_box or added_sphere")
    main(Path(sys.argv[1]), os.environ["POINT_SET"].split("_")[1])
