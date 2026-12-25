"""Test planar conversion motion, rebalancing and recovered histories on real ranks."""
import csv
from pathlib import Path
import sys
from tempfile import TemporaryDirectory

from rank_mixed import ROOT, COLS, check, frame, invoke, observe
sys.path.insert(0, "rust/reports/9st")
from check import verify

PLANES = {"sheet": "AB", "catalyst": "A", "substrate": "B"}


def height(face, records):
    for t, (state, counts, labels) in records.items():
        assert len(state) == 2 and all(p[3] is None for p in state.values())
        for i, kind in enumerate("AB"):
            z = state[i][2][2]
            assert z == -50. if kind in PLANES[face] else z >= -50.


def stock(src, case, face, single, out):
    # Use only completed stock trajectories. Step one precedes all documented overlaps.
    start, end = 1, 10
    original = frame(src, start)
    args = ["--import-cpp", "restart1.dat"]
    serial = invoke(src, "stock", [*args, "--cpp-rng", "rng_state1", "--export-cpp"], start)
    assert frame(serial) == original
    control = None
    for name, inputs, ranks in [
        ("stock-native", ["--import-native", "stock/restart.rsdat"], 1),
        ("stock-text", args, 4),
    ]:
        folder = invoke(src, name, ["-s", case[-1], *inputs], end, ranks, 1, ranks==4)
        rows, series, details = observe(folder, ranks, start, end, [0], single)
        assert not any(series) and rows[1][2] == original[2]
        height(face, rows)
        if control is not None:
            assert rows == control
        control = rows
        out.writerow([face,case,name,start,end,ranks,1,int(ranks==4),*details])


class Writer:
    def __init__(self, out, face):
        self.out = out
        self.face = face

    def writerow(self, row):
        self.out.writerow([self.face, *row[1:]])


def main(face, root, stream):
    assert face in PLANES
    assert len(verify(Path("rust/reports/9st"), root)) == 400
    out = csv.writer(stream, delimiter="\t", lineterminator="\n")
    out.writerow(["face", *COLS[1:]])
    for kind in ("forward", "reverse", "mirror", "before", "after"):
        single = kind not in ("before", "after")
        for seed in range(1,5):
            case = f"box-{face}{kind}-{seed}"
            src = root/case
            runs = check(src, "9rw" if single else "9rq", case, Writer(out, face))
            for rows, series in runs.values():
                assert not any(series)
                height(face, rows)
            if face != "sheet" and kind != "mirror":
                stock(src, case, face, single, out)
            stream.flush()
            print(case, "complete")


if __name__ == "__main__":
    face = sys.argv[2]
    with TemporaryDirectory(dir="/tmp") as tmp, (ROOT/(face+".tsv")).open("x") as f:
        main(face, Path(tmp), f)
