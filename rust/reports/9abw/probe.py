"""Localize the two changed P9 catalyst histories without repeating the ensembles."""
from pathlib import Path
import csv
import shutil
import sys

sys.path.insert(0, "rust/pbs")
from rank_surface_rates import MODES, merged_labels, prepare, height, verify
from rank_mixed import ROOT, invoke, observe

CASES = ("before", "after")


def single(work, kind, mode):
    folder = work / f"box-catalyst{kind}-4"
    args = ["-s", "4"]
    start = 0
    first = None
    if mode in MODES:
        copy = work / (mode+"-"+folder.name)
        copy.mkdir()
        for f in ("parms.inp", "initial.txt", "A.mol", "B.mol"):
            shutil.copyfile(folder / f, copy / f)
        folder = copy
        prepare(folder, kind, mode)
    shutil.copyfile(folder/"parms.inp", folder/"model.inp")
    if mode == "fresh":
        args += ["-c", "initial.txt"]
    elif mode == "stock-native":
        start = 1
        invoke(folder, "stock", ["--import-cpp", "restart1.dat", "--cpp-rng", "rng_state1", "--export-cpp"], 1)
        args += ["--import-native", "stock/restart.rsdat"]
    else:
        start = 4
        invoke(folder, "serial", args + ["-c", "initial.txt", "--export-cpp"], 1)
        edit = ["-a", "change.inp"]
        initial = invoke(folder, "one", args + ["--import-native", "serial/restart.rsdat"] + edit, 4, 1)
        first, _, _ = observe(initial, 1, 1, 4, [0], False, arrows=mode != "original")
        args = ["-r", "one/restart-4/manifest", *edit, "-a", "reset.inp"]
    path = invoke(folder, mode, args, 10, 1)
    rows, series, details = observe(path, 1, start, 10, [0]*start, False, arrows=mode in ("both", "back"))
    assert not any(series)
    height("catalyst", rows)
    if first:
        assert rows[4] == first[4]
        rows = {**first, **rows}
    values = merged_labels({t:v for t, v in rows.items() if t}, kind)
    return details, values


def main():
    work = ROOT/"cuts"
    work.mkdir()
    assert len(verify(Path("rust/reports/9st"), work)) == 400
    with (ROOT/"samples.tsv").open("x") as stream, (ROOT/"steps.tsv").open("x") as f:
        data = csv.writer(stream, delimiter="\t", lineterminator="\n")
        steps = csv.writer(f, delimiter="\t", lineterminator="\n")
        data.writerow("case run frames switches joins releases cross migrated reports pose counts labels transitions".split())
        steps.writerow("case run step P net returns Ax Ay Az Bx By Bz".split())
        for kind in CASES:
            case = f"box-catalyst{kind}-4"
            for mode in ("fresh", "stock-native", *MODES):
                details, values = single(work, kind, mode)
                data.writerow([case, mode, *details])
                for t, (state, counts, labels) in values.items():
                    steps.writerow([case, mode, t, counts[-1], labels["net"], labels["down"]-1,
                                    *state[0][2], *state[1][2]])
                print(case, mode, details[:7])
                stream.flush()
                f.flush()


if __name__ == "__main__":
    main()
