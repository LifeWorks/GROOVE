"""Uninstrumented wall times and full Rust output comparisons on one CPU."""
from contextlib import ExitStack
import csv
from pathlib import Path
import os
import shutil
import statistics
import subprocess
import sys
import time

import acceptance_speed as bench


def digests(data):
    return {str(f.relative_to(data)): bench.fingerprint(f.read_bytes())
            for f in sorted(data.rglob("*")) if f.is_file()}


def compare(timings, rows, summary, output, agreement):
    bins = {**bench.bins, "before": Path.cwd() / "old/release/nerdss-rs"}
    cpu = min(os.sched_getaffinity(0))
    os.sched_setaffinity(0, {cpu})
    timings.writerow("case repeat order engine cpu exit wall_ns initial_sha256 final_sha256 rng4996_sha256".split())
    rows.writerow("case repeat engine iteration time_s products_or_P species counts".split())
    summary.writerow("case engine min_s median_s max_s cpp_over_engine before_over_engine".split())
    output.writerow("case file rust_sha256".split())
    agreement.writerow("case repeat equal_samples samples initial_max_nm final_max_nm rng_equal final_counts_equal rust_files_equal".split())
    # One warmup followed by a balanced Latin square on the same core.
    order = list(bins)
    for name in bench.cases:
        measured = {key: [] for key in bins}
        reference = {}
        for rep in range(4):
            results, files = {}, {}
            start = max(0, rep-1)
            for index, engine in enumerate(order[start:] + order[:start]):
                folder = Path("runs") / name / f"{engine}-{rep}"
                shutil.copytree(Path("inputs") / name, folder)
                assert os.sched_getaffinity(0) == {cpu}
                with (folder / "solver.log").open("w") as log:
                    begin = time.monotonic_ns()
                    proc = subprocess.run([bins[engine], "-f", "model.inp", "-s", bench.seed],
                                          cwd=folder, stdout=log, stderr=log, timeout=270)
                    wall = time.monotonic_ns() - begin
                proc.check_returncode()
                result = bench.read_result(name, folder, engine, rep, rows)
                timings.writerow([name, rep, index, engine, cpu, proc.returncode, wall, *result[-1]])
                print(name, rep, engine, wall)
                if rep:
                    measured[engine].append(wall / 1e9)
                assert reference.setdefault(engine, result) == result, (name, engine, rep)
                results[engine] = result
                if engine != "cpp":
                    files[engine] = digests(folder / "DATA")
                    assert "restart.rsdat" in files[engine]
            assert files["before"] == files["rust"], (name, rep, "Rust outputs differ")
            if rep:
                assert files["rust"] == first, (name, rep, "Rust repeat differs")
            else:
                first = files["rust"]
                for file, digest in first.items():
                    output.writerow([name, file, digest])
            a, b = results["cpp"], results["rust"]
            assert a[0][0] == b[0][0]
            same = sum(l == r for l, r in zip(a[0], b[0]))
            delta = bench.xyz_delta(a[1], b[1]), bench.xyz_delta(a[2], b[2])
            rng = a[3][2] == b[3][2]
            if name == "free":
                assert same == len(a[0]) and rng and delta == (0, 0)
            agreement.writerow([name, rep, same, len(a[0]), *delta, int(rng), int(a[0][-1] == b[0][-1]), len(first)])
        median = {key: statistics.median(values) for key, values in measured.items()}
        for key in bins:
            summary.writerow([name, key, *sorted(measured[key]),
                              median["cpp"] / median[key], median["before"] / median[key]])


if __name__ == "__main__":
    if sys.argv[1] == "prepare":
        bench.prepare_inputs()
    else:
        assert sys.argv[1] == "compare"
        with ExitStack() as stack:
            compare(*(csv.writer(stack.enter_context(Path(f"{name}.tsv").open("w", buffering=1)),
                                 delimiter="\t", lineterminator="\n")
                      for name in ("timings", "output_rows", "summary", "files", "agreement")))
