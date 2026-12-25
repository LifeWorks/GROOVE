"""Change planar contact rates across native, text, MPI and hybrid checkpoints."""
import csv
from pathlib import Path
import shutil
import sys
from tempfile import TemporaryDirectory

from rank_mixed import ROOT, COLS, frame, invoke, observe
from rank_surface_conversions import PLANES, height, verify
from point_surface_stages import KINDS, prepare

MODES = ("original", "both", "back")


def merged_labels(records, kind):
    result = {}
    for step, (state, counts, labels) in records.items():
        values = dict(labels)
        if "up" in labels:
            values["net"] = values.pop("up") - values.pop("back")
        # The free P -> U label starts at the initial number of B copies.
        assert ("down" in values) == (kind in ("before", "after"))
        returns = values["down"] - 1 if "down" in values else 0
        assert returns >= 0
        assert values["net"] - returns == int(counts[-1]), (step, counts, labels)
        result[step] = (state, counts, values)
    return result


def check(src, case, face, kind, mode, out, stream):
    prepare(src, kind, mode)
    shutil.copyfile(src/"parms.inp", src/"model.inp")
    single = mode == "original" and kind not in ("before", "after")
    seed = case[-1]
    serial = invoke(src, "serial", ["-s", seed, "-c", "initial.txt", "--export-cpp"], 1)
    labels = frame(serial)[2]
    native = ["-s", seed, "--import-native", "serial/restart.rsdat"]
    text = ["-s", seed, "--import-cpp", "serial/restart.dat"]
    first = ["-a", "change.inp"]
    both = [*first, "-a", "reset.inp"]
    common = {}

    def resume(name, step):
        return ["-r", f"{name}/restart-{step}/manifest"]

    for name, args, start, end, n, workers, balance in [
        ("one", native+first, 1, 4, 1, 1, False),
        ("other", text+first, 1, 4, 4, 1, True),
        ("hybrid", native+first, 1, 2, 2, 2, False),
        ("changed", resume("hybrid", 2)+first, 2, 4, 4, 1, False),
        ("return", resume("one", 4)+both, 4, 10, 1, 1, False),
        ("balanced", resume("other", 4)+both, 4, 10, 4, 1, True),
        ("pause", resume("changed", 4)+both, 4, 6, 2, 2, False),
        ("continue", resume("pause", 6)+both, 6, 10, 4, 1, False),
    ]:
        path = invoke(src, name, args, end, n, workers, balance)
        records, series, details = observe(path, n, start, end, [0]*start, single,
                                           arrows=mode != "original")
        assert not any(series)
        height(face, records)
        if start == 1:
            assert labels == records[start][2], (case, mode, name, labels, records[start][2])
        for t, value in records.items():
            assert common.setdefault(t, value) == value, (case, mode, name, t, value, common[t])
        out.writerow([face, case, mode, name, start, end, n, workers, int(balance), *details])
        stream.flush()
    assert len(common) == 10
    return merged_labels(common, kind)


def main(root, face, stream):
    assert face in PLANES
    assert len(verify(Path("rust/reports/9st"), root)) == 400
    out = csv.writer(stream, delimiter="\t", lineterminator="\n")
    out.writerow(["face", "case", "declaration", *COLS[2:]])
    for kind in KINDS:
        for seed in range(1, 5):
            case = f"box-{face}{kind}-{seed}"
            for mode in MODES[:1] if kind in ("forward", "mirror") else MODES:
                src = root/(mode+"-"+case)
                src.mkdir()
                for name in ("parms.inp", "A.mol", "B.mol", "initial.txt"):
                    shutil.copyfile(root/case/name, src/name)
                records = check(src, case, face, kind, mode, out, stream)
                if mode == "original":
                    control = records
                if mode == "both":
                    assert records == control, (case, mode)
                print(case, mode, "complete")


if __name__ == "__main__":
    face = sys.argv[2]
    with TemporaryDirectory(dir="/tmp") as tmp, (ROOT/(face+".tsv")).open("x") as out_file:
        main(Path(tmp), face, out_file)
