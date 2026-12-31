"""Compare installed workbench, CLI and Qt evidence using the installed wheel."""
import argparse
import csv
import hashlib
import json
from pathlib import Path

import groove
from groove import _native


def rows(path):
    with path.open(encoding="utf-8", newline="") as stream:
        header, *data = csv.reader(stream)
    assert data and all(len(line) == len(header) for line in data), path
    return header, [tuple(map(float, line)) for line in data]


def equal(*files):
    data = files[0].read_bytes()
    assert data
    for item in files[1:]:
        assert data == item.read_bytes(), (files[0], item)
    print(files[0].name, len(data), hashlib.sha256(data).hexdigest(), len(files), "matches")


def main(install, qt, public):
    # The Qt scenario saves a fixed run, two fresh streams and a stopped process.
    assert groove.__version__ == "1.0.0"
    desk = qt / "Qt input"
    fixed = []
    for receipt in desk.glob("groove-run-*/1/run.json"):
        record = json.loads(receipt.read_text())
        if record["seed"] == 123 and record["status"] == "completed":
            fixed.append(receipt.parent / "DATA")
    launched, = fixed
    old = install / "upgrade"
    replay = old / "previous/1"
    for name in ("model.inp", "coords.txt", "A.mol"):
        equal(desk / name, old / "deck" / name, replay / name)
    assert groove.check_model(desk / "model.inp") == 4
    # Read the two writer versions from the actual parent and resumed records.
    previous, current = (json.loads((part / "run.json").read_bytes())["groove_version"]
                         for part in (replay, replay / "part-001"))
    assert previous == "0.9.0" and current == groove.__version__
    controls = [old / ("direct-" + version.replace(".", "")) for version in (previous, current)]
    trials = [launched, qt / "direct", *controls]
    for name in ("restart.rsdat", "PDB/4.pdb"):
        equal(*(root / name for root in trials + [replay / "part-001/DATA"]))
    for name in ("copy_numbers_time.dat", "observables_time.dat", "histogram_complexes_time.dat"):
        equal(*(root / name for root in trials + [replay / "joined-001/DATA"]))
    print(f"PASS seed 123, Qt and direct {previous}/{current} solvers, native resume and three joined histories")

    group = install / "interaction/Experiment β/runs-002"
    data = group / "1/DATA"
    paths = [str(group / n / "DATA/copy_numbers_time.dat") for n in ("1", "2")]
    fields, t, cols = _native.counts(paths[0])
    assert len(t) == 7 and fields[0:2] == ["A(c)", "A(q)"]
    full = list(zip(t, *cols))
    assert rows(group / "export-010/counts.csv") == (["Time (s)", *fields], full)
    assert rows(group / "export-009/counts.csv")[1] == full[1:5]
    assert rows(qt / "species.csv") == (["Time (s)", fields[0]], list(zip(t, cols[0]))[:5])
    summed = [(stamp, a + b) for stamp, a, b in zip(t, *cols[:2])]
    assert rows(group / "export-002/sum.csv")[1] == summed
    assert rows(qt / "sum.csv")[1] == summed[:5]
    assert rows(group / "export-003/observables.csv")[1] == rows(data / "observables_time.dat")[1]
    print("PASS all native timestamps and counts, interval, sum, observables and both Qt chart CSVs")

    expected = _native.ensemble(paths, [fields[0]])
    _, stats = rows(group / "export-001/ensemble.csv")
    assert len(expected) == len(stats) == len(t)
    assert [(s, fields[0], n, mean, sd, sem) for s, mean, sd, sem, n, _, _ in stats] == expected
    if public:
        df = groove.ensemble(paths, [fields[0]])
        assert list(df.itertuples(index=False, name=None)) == expected
        print("PASS public Python DataFrame with all seven independent-run estimates")
    print("PASS installed PyO3 ensemble time, column, n, mean, sample SD, SEM", expected[1])

    histogram = _native.Histogram(str(data / "histogram_complexes_time.dat"))
    assert histogram.data()[0] == t
    mono, di = histogram.series([{"A": 1}, {"A": 2}])
    assert rows(group / "export-004/composition.csv")[1] == list(zip(t, mono, di))
    assert rows(group / "export-005/sizes.csv")[1] == list(zip(t, *histogram.sizes([], [])))
    assert rows(group / "export-006/distribution.csv")[1] == [(1, mono[1]), (2, di[1])]
    _, matrix, samples = _native.history(str(data / "transition_matrix_time.dat"), "A")[-1]
    assert rows(group / "export-007/transitions.csv")[1] == [
        (i, *row) for i, row in enumerate(matrix, 1)]
    assert rows(group / "export-008/lifetimes.csv")[1] == [
        (i, value) for i, values in enumerate(samples, 1) for value in values]
    print("PASS Python bindings match all ten native exports including histogram, matrix and lifetimes")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("install", type=Path)
    parser.add_argument("qt", type=Path)
    parser.add_argument("--public", action="store_true")
    args = parser.parse_args()
    main(args.install, args.qt, args.public)
