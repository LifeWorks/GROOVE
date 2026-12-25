"""Distributed changes on one type with fixed competing partners of other widths."""
import csv
from itertools import product

import domain_assembly_turnover as check
from domain_assemblies import root, run, digest
from mixed_body_inputs import prepare


def setup(target, mode, sphere):
    folder = root/("ABC"[target]+"_"+mode+("_sphere" if sphere else "_box"))
    return prepare(folder, target, mode, sphere)


def compare(target, mode, sphere, out, detail, result, history):
    folder, mix, labels, rates = setup(target, mode, sphere)
    path = folder/"model.inp"
    sparse = path.read_text()
    initial = {name:int(name in ("added","lost")) for name in set(labels.values())-{"bound"}}
    checkpoints = {0: (({0:0, 1:0, 2:0}, set(), 3, 0, initial), 0, "")}
    for label, layout, workers, start, end, parent, hierarchical in check.layouts:
        path.write_text(sparse.replace("trajWrite = 2", "trajWrite = 1") if label == "one" else sparse)
        dest, n = run(folder, start, end, label, layout, workers, parent, hierarchical=hierarchical)
        merged, frames = check.physical(mode, labels, dest, n, start, end, checkpoints, detail,
                                        rates, width=mix.width, mixture=mix)
        if label == "one":
            full = merged
        else:
            expected = check.interval(full, folder, start, end, frames)
            for key in check.outputs:
                assert merged[key] == expected[key], (folder, label, key)
        out.writerow([folder.name, label, n, workers, start, end, *(digest(merged[k]) for k in check.outputs)])
        result.flush()
        history.flush()


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    with (root/"mixture.tsv").open("w") as result, (root/"mixed_components.tsv").open("w") as history:
        out = csv.writer(result, delimiter="\t", lineterminator="\n")
        detail = csv.writer(history, delimiter="\t", lineterminator="\n")
        out.writerow(["case", "run", "ranks", "threads", "start", "end", *check.outputs])
        detail.writerow(("case run step writer allocated live created removed bonds bound "
                         "active retained components").split())
        for args in product(range(3), ("birth", "empty", "replace", "state"), (False, True)):
            compare(*args, out, detail, result, history)
    print("144 mixed-template turnover segments matched")
