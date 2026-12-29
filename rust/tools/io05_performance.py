"""Bounded paired measurements of archived ioNERDSS analysis workloads."""
from __future__ import annotations

import csv
import gc
import gzip
import hashlib
import json
import logging
import os
from pathlib import Path
import platform
import shutil
from statistics import median
import subprocess
import sys
import tarfile
import tempfile
from time import perf_counter_ns

import numpy as np
import pandas as pd

import groove
from groove import _native
from groove.analysis.io import parser as native_io
from groove.analysis.processing import transitions as native_math
import ionerdss
from ionerdss.analysis import Analyzer as Reference
from ionerdss.analysis.io import parser as original_io
from ionerdss.analysis.processing import transitions as original_math

COUNT_REPEATS = 32
SERIES_REPEATS = 16
REF, NEW = "ioNERDSS", "GROOVE"
IMPLEMENTATIONS = {REF: (Reference, original_io, original_math),
                   NEW: (groove.Analyzer, native_io, native_math)}
FAMILIES = ("counts", "discover", "series", "transition", "convert", "directory")
OUT = Path.cwd()
DATA = Path(__file__).resolve().parents[1] / "reports/io05/performance"


def unpack(tmp):
    expected = {filename: value for value, filename in
                (line.split() for line in (DATA / "SHA256SUMS").read_text().splitlines())}
    source = DATA / "observations.tar.gz"
    assert hashlib.sha256(source.read_bytes()).hexdigest() == expected[source.name]
    with gzip.open(DATA / "manifest.tsv.gz", "rb") as stream:
        manifest = stream.read()
    assert hashlib.sha256(manifest).hexdigest() == expected["manifest.tsv"]
    with tarfile.open(source) as archive:
        archive.extractall(tmp, filter="data")
    checked = 0
    for row in csv.DictReader(manifest.decode().splitlines(), delimiter="\t"):
        blob = (tmp / row["member"]).read_bytes()
        assert hashlib.sha256(blob).hexdigest() == row["sha256"]
        checked += 1
    assert checked == 3 * 1944 + 6 + 1 + 7
    print("Matched manifest", checked, expected)


def table_equal(a, b):
    pd.testing.assert_frame_equal(a, b, check_exact=False, rtol=1e-14, atol=0)
    np.testing.assert_array_equal(a.iloc[:, 1:].values, b.iloc[:, 1:].values)


def prepared(analysis, tmp):
    sims = sorted(analysis(tmp / "series").simulations, key=lambda s: s.id)
    assert len(sims) == 2
    for sim in sims:
        assert len(sim.data.hist_times) == 1001
    return sims


def history(parser, stats, filename):
    transitions, lifetimes = parser.parse_transition_file(filename)
    matrix = transitions[-1]["matrix"]
    dist = stats.compute_size_distribution_transition_matrix(matrix)
    return (transitions, lifetimes, dist, stats.compute_free_energy(dist),
            stats.compute_transition_probabilities(matrix))


def summary(sims):
    return [(s.get_time_series({"IL": 1}), s.get_largest_size_time_series(),
             s.get_average_size_time_series()) for _ in range(SERIES_REPEATS) for s in sims]


def collection(analysis, root):
    # New instances each call. Force lazy data, compute series, export the full summary.
    runs = sorted(analysis(root).simulations, key=lambda sim: sim.id)
    rows = []
    for sim in runs:
        times, largest = sim.get_largest_size_time_series()
        _, average = sim.get_average_size_time_series()
        rows.append((sim.id, len(times), times[-1], largest[-1], average[-1],
                     len(sim.data.copy_numbers), len(sim.data.transitions)))
    table = pd.DataFrame(rows, columns=["run", "frames", "last", "largest", "average",
                                        "copy_rows", "transitions"])
    return runs, table.to_csv(index=False)


def check_directory(a, b):
    # Every row of every returned table, including source times and sparse columns.
    assert len(a[0]) == len(b[0]) == 1944
    for s, t in zip(a[0], b[0]):
        assert s.id == t.id
        x, y = s.data, t.data
        assert x.hist_comps == y.hist_comps, s.id
        np.testing.assert_array_equal(x.hist_times, y.hist_times)
        np.testing.assert_array_equal(x.hist_matrix.toarray(), y.hist_matrix.toarray())
        assert x.transitions == y.transitions == [] and x.lifetimes == y.lifetimes == [], s.id
        table_equal(x.copy_numbers, y.copy_numbers)
    assert a[1] == b[1]
    (OUT/"end_to_end.csv").write_text(a[1])


def convert(which, root, output):
    if which == REF:
        ionerdss.convert_simularium(str(root), str(output.with_suffix("")), output_format="json")
    else:
        groove.Trajectory(root).simularium(output, format="json")
    return output


def compare(task, result):
    a, b = result[REF], result[NEW]
    if task == "counts":
        rows = total = 0
        for x, y, raw in zip(a, b, result["PyO3"], strict=True):
            table_equal(x, y)
            fields, times, columns = raw
            rows += len(times)
            assert len(times) == 1001
            assert list(x.columns) == ["Time (s)", *fields]
            np.testing.assert_allclose(x.iloc[:, 0].values, times, rtol=1e-14, atol=0)
            np.testing.assert_array_equal(x.iloc[:, 1:].values.T, columns)
            total += int(np.asarray(columns).sum())
        assert (rows, total) == result["Rust"]
    elif task == "discover":
        assert sorted((s.id, s.path) for s in a) == sorted((s.id, s.path) for s in b)
        assert len(a) == len(b) == 1944
    elif task == "transition":
        assert len(a[0]) == len(b[0]) == len(a[1]) == 2
        for old, new in zip(a[0], b[0]):
            assert old["time"] == new["time"]
            assert old["matrix"].shape == (500, 500)
            np.testing.assert_array_equal(old["matrix"], new["matrix"])
        assert a[1] == b[1]
        for old, new in zip(a[2:], b[2:]):
            pd.testing.assert_frame_equal(old, new, rtol=1e-14, atol=0, check_exact=False)
        np.testing.assert_array_equal(a[2]["count"], b[2]["count"])
    elif task == "series":
        for old, new in zip(a, b, strict=True):
            for i, ((tx, vx), (ty, vy)) in enumerate(zip(old, new, strict=True)):
                np.testing.assert_array_equal(tx, ty)
                if i < 2:
                    np.testing.assert_array_equal(vx, vy)
                else:
                    np.testing.assert_allclose(vx, vy, rtol=1e-14, atol=0, equal_nan=True)
    elif task == "directory":
        check_directory(a, b)
    elif task == "convert":
        x, y = (json.loads(f.read_text()) for f in (a, b))
        assert x == y and x["trajectoryInfo"]["totalSteps"] == 5
        assert len(x["spatialData"]["bundleData"]) == 5
        assert len(x["trajectoryInfo"]["trajectoryTitle"]) > 0
    else:
        raise ValueError(task)


def check_titles(tmp):
    # Reproduce the old control outside the timing loop. Keep both files.
    pair = [convert(key, tmp/"replay", OUT/f"control-{key}.simularium") for key in (REF, NEW)]
    x, y = (json.loads(p.read_text()) for p in pair)
    for doc, path in zip((x, y), pair):
        assert doc["trajectoryInfo"]["trajectoryTitle"] == str(path.with_suffix(""))
    assert x != y
    a = x["trajectoryInfo"]
    b = y["trajectoryInfo"]
    assert set(a) == set(b) and [k for k in a if a[k] != b[k]] == ["trajectoryTitle"]
    assert set(x) == set(y) and [k for k in x if x[k] != y[k]] == ["trajectoryInfo"]
    print("PASS #675 original title mismatch isolated. Control files retained.")


def run(tmp, native, writer, families=FAMILIES):
    input_files = sorted((tmp/"series").glob("*/DATA/copy_numbers_time.dat"))
    assert len(input_files) == 2
    paths = list(map(str, input_files))
    root = tmp / "collection"
    for task in families:
        initialized = {}
        if task == "series":
            for name, (analysis, _, _) in IMPLEMENTATIONS.items():
                initialized[name] = prepared(analysis, tmp)
        for trial in range(4):
            calls = {}
            for name, (analyzer, parser, stats) in IMPLEMENTATIONS.items():
                if task == "counts":
                    calls[name] = lambda p=parser: [
                        p.parse_copy_numbers(f) for _ in range(COUNT_REPEATS) for f in input_files]
                elif task == "discover":
                    calls[name] = lambda a=analyzer: a(root).simulations
                elif task == "transition":
                    calls[name] = lambda p=parser, m=stats: history(
                        p, m, tmp / "history/transition_matrix_time.dat")
                elif task == "series":
                    calls[name] = lambda key=name: summary(initialized[key])
                elif task == "directory":
                    calls[name] = lambda a=analyzer: collection(a, root)
                elif task == "convert":
                    calls[name] = lambda key=name: convert(
                        key, tmp/"replay", tmp/f"paired-{trial}.simularium")
            if task == "counts":
                calls["PyO3"] = lambda: [
                    _native.counts(f) for _ in range(COUNT_REPEATS) for f in paths]
                calls["Rust"] = lambda: subprocess.check_output(
                    [native, str(COUNT_REPEATS), *paths], text=True)
            order = list(calls)
            if trial % 2:
                order.reverse()
            result = {}
            for i, key in enumerate(order):
                gc.collect()
                begin = perf_counter_ns()
                result[key] = calls[key]()
                elapsed = perf_counter_ns() - begin
                if key == "Rust":
                    elapsed, rows, total = map(int, result[key].split())
                    result[key] = (rows, total)
                if task == "convert":
                    # Move the original file before the next implementation gets the same destination.
                    saved = OUT / f"{key}-{trial}.simularium"
                    assert not saved.exists()
                    result[key] = Path(shutil.move(result[key], saved))
                    info = json.loads(saved.read_text())["trajectoryInfo"]
                    assert info["trajectoryTitle"] == str(tmp / f"paired-{trial}")
                writer.writerow([task, key, trial, i, elapsed])
                print(task, key, trial, elapsed)
            compare(task, result)
            print("PASS", task, trial)
            del result


def main():
    assert len(os.sched_getaffinity(0)) == 1
    logging.disable(logging.WARNING)
    versions = [platform.python_version(), ionerdss.__version__, groove.__version__,
                np.__version__, pd.__version__]
    assert versions[1:3] == ["2.2.5", "0.5.0"]
    print("Versions", versions, platform.node(), os.sched_getaffinity(0))
    with tempfile.TemporaryDirectory(dir="/tmp", prefix="groove-times-") as d:
        tmp = Path(d)
        unpack(tmp)
        if sys.argv[1] == "--verify-directory":
            check_directory(*(collection(a, tmp/"collection") for a, _, _ in IMPLEMENTATIONS.values()))
            print("PASS disabled schedules, counts, histograms, largest and weighted size across 1944 runs")
            return
        with (OUT / "raw.tsv").open("x", buffering=1) as f:
            writer = csv.writer(f, delimiter="\t", lineterminator="\n")
            writer.writerow(["task", "path", "trial", "position", "nanoseconds"])
            resume = os.environ.get("RESUME_TIMING")
            if resume:
                check_titles(tmp)
                prefix = FAMILIES[:FAMILIES.index("convert")]
                with (Path(resume)/"raw.tsv").open() as previous:
                    rows = [r for r in csv.reader(previous, delimiter="\t") if r[0] in prefix]
                for k in prefix:
                    assert all(f"PASS {k} {trial}" in (Path(resume)/"job.log").read_text()
                               for trial in range(4))
                    assert len([r for r in rows if r[0] == k]) == (16 if k == "counts" else 8)
                writer.writerows(rows)
                print("Retained", len(rows), "passed rows from", resume)
                run(tmp, Path(sys.argv[1]).resolve(), writer, FAMILIES[len(prefix):])
            else:
                run(tmp, Path(sys.argv[1]).resolve(), writer)
    with (OUT / "raw.tsv").open() as f:
        samples = list(csv.DictReader(f, delimiter="\t"))
    with (OUT / "summary.tsv").open("x") as f:
        writer = csv.writer(f, delimiter="\t", lineterminator="\n")
        writer.writerow(["task", "path", "median_ms", "min_ms", "max_ms", "speedup"])
        for task in FAMILIES:
            for key in (REF, NEW, "PyO3", "Rust") if task == "counts" else (REF, NEW):
                numbers = [int(row["nanoseconds"])/1e6 for row in samples if row["task"] == task
                           and row["path"] == key and row["trial"] != "0"]
                assert len(numbers) == 3
                current = median(numbers)
                if key == REF:
                    baseline = current
                ratio = baseline / current if key in IMPLEMENTATIONS else None
                writer.writerow([task, key, f"{current:.6f}", f"{min(numbers):.6f}",
                                 f"{max(numbers):.6f}", f"{ratio:.4f}" if ratio else "-"])
    print((OUT/"summary.tsv").read_text())


if __name__ == "__main__":
    main()
