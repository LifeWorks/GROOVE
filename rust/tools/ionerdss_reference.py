"""Compare the GROOVE reader with ioNERDSS 2.2.5 on unmodified v0.4.1 outputs."""
from hashlib import sha256
import io
from pathlib import Path
import subprocess
import sys

import numpy as np
import pandas as pd
from ionerdss.analysis import Analyzer
from ionerdss.analysis.processing import transitions

ROOT = Path(__file__).resolve().parents[1]
REFERENCE_TREE = "8e43ce737c4ed866e5ae378302b5ba90deeff3da"


def verify_reference(samples):
    upstream = Path(transitions.__file__).resolve().parents[3]
    tree = subprocess.check_output(
        ["git", "-C", upstream, "rev-parse", "HEAD:ionerdss"], text=True
    ).strip()
    if tree != REFERENCE_TREE:
        raise ValueError(f"Expected ioNERDSS 2.2.5 package tree, got {tree}")
    subprocess.run(["git", "-C", upstream, "diff", "--exit-code", "HEAD", "--", "ionerdss"],
                   check=True)
    for line in (ROOT / "reports/ionerdss/377792.files.sha256").read_text().splitlines():
        digest, name = line.split()
        if sha256((samples / name).read_bytes()).hexdigest() != digest:
            raise ValueError(f"Unexpected input for {name}")
    print(f"Verified ioNERDSS tree {tree} and all six reference files")


class Comparison:
    def __init__(self, binary, out):
        self.binary = binary
        self.out = out
        self.out.mkdir()
        self.rows = []

    def read(self, name, *args):
        raw = subprocess.check_output([self.binary, *args])
        (self.out / f"{name}.csv").write_bytes(raw)
        return pd.read_csv(io.BytesIO(raw), float_precision="round_trip")

    def compare(self, name, actual, expected):
        # Writes, size indices, times, counts and labels are exact. Compare
        # only the derived ratios and logarithms with a numerical tolerance.
        if list(actual.columns) != list(expected.columns):
            raise ValueError(f"Unexpected columns in {name}: {list(actual.columns)}")
        expected.to_csv(self.out / f"{name}.python.csv", index=False, na_rep="NaN")
        max_error = 0.
        for col in expected.columns:
            got, want = actual[col].to_numpy(), expected[col].to_numpy()
            if col in ("probability", "growth_prob", "shrink_prob", "free_energy", "mass_weighted_average"):
                np.testing.assert_allclose(got, want, rtol=1e-14, atol=0., equal_nan=True,
                                           err_msg=f"{name} {col}")
                keep = np.isfinite(want)
                if keep.any():
                    max_error = max(max_error, float(np.max(np.abs(got[keep] - want[keep]))))
            else:
                np.testing.assert_array_equal(got, want, err_msg=f"{name} {col}")
        self.rows.append([name, len(actual), len(actual.columns), int(actual.isna().sum().sum()), max_error])

    def matrix(self, name, matrix, path, *flags):
        actual = self.read(name, "transitions", "--matrix", *flags, path)
        expected = pd.DataFrame(matrix, columns=[str(x + 1) for x in range(matrix.shape[1])])
        expected.insert(0, "to_size", np.arange(1, matrix.shape[0] + 1))
        self.compare(name, actual, expected)

    def statistics(self, analyzer, sim):
        path = sim.path / "DATA/transition_matrix_time.dat"
        matrix = sim.get_transition_matrix()
        self.matrix("full-matrix", matrix, path)
        expected = analyzer.compute_free_energy(sim).merge(
            transitions.compute_transition_probabilities(matrix), on="size")
        self.compare("full", self.read("full", "transitions", path), expected)

        window = (3e-7, 9e-7)
        counts = sim.get_transition_matrix(window)
        flags = ["--type", "A", "--window", *map(str, window)]
        self.matrix("window-matrix", counts, path, *flags)
        distribution = transitions.compute_size_distribution_transition_matrix(counts)
        expected = transitions.compute_free_energy(distribution, temperature=2.).merge(
            transitions.compute_transition_probabilities(counts, symmetric=False), on="size")
        csv = self.read("window", "transitions", *flags, "--temperature", "2", "--no-symmetry", path)
        self.compare("window", csv, expected)

        pairs = [(size, t) for size in range(1, len(matrix) + 1) for t in sim.get_lifetimes(size)]
        self.compare("lifetimes", self.read("lifetimes", "lifetimes", path),
                     pd.DataFrame(pairs, columns=["size", "lifetime_s"]))

    def multi_type(self, sim):
        path = sim.path / "DATA/transition_matrix_time.dat"
        combined = sim.get_transition_matrix()
        if combined.shape != (32, 16):
            raise ValueError("Recheck #652 before interpreting this version of the reference")
        # Compare each type directly to its own labeled records in the file.
        # No single 32 by 16 transition table describes these data.
        last = path.read_text().split("time: ")[-1].splitlines()
        for kind in ("A", "B"):
            start = last.index(kind) + 1
            raw = np.array([list(map(int, r.split())) for r in last[start:start + 16]])
            self.matrix(f"type-{kind}", raw, path, "--type", kind)
        ambiguous = subprocess.run([self.binary, "transitions", path], capture_output=True)
        if not ambiguous.returncode or ambiguous.stdout or b"--type" not in ambiguous.stderr:
            raise AssertionError("A multi-type file must require --type")
        print("PASS #652 two named 16 by 16 matrices and explicit type selection")

    def series(self, sim):
        path = sim.path / "DATA/histogram_complexes_time.dat"
        for label, selection in [
            ("sizes", {}),
            ("only-A", {"include": ["A"], "only_count_these": ["A"]}),
            ("no-A", {"exclude": ["A"]}),
        ]:
            times, largest = sim.get_largest_size_time_series(**selection)
            other_times, mean = sim.get_average_size_time_series(**selection)
            np.testing.assert_array_equal(times, other_times)
            args = []
            for key, values in selection.items():
                for value in values:
                    flag = "count" if key == "only_count_these" else key
                    args += ["--" + flag, value]
            name = f"{sim.id}-{label}"
            expected = pd.DataFrame({"Time (s)": times, "largest_size": largest,
                                     "mass_weighted_average": mean})
            self.compare(name, self.read(name, "sizes", *args, path), expected)

        name = sim.id + "-counts"
        self.compare(name, self.read(name, "counts", sim.path / "DATA/copy_numbers_time.dat"),
                     sim.data.copy_numbers)
        name = sim.id + "-composition"
        times, series = sim.get_time_series({"A": 1})
        self.compare(name, self.read(name, "histogram", "--composition", "A=1", path),
                     pd.DataFrame({"Time (s)": times, "count": series}))

    def save(self):
        report = pd.DataFrame(self.rows, columns=["case", "rows", "columns", "nan", "max_abs_error"])
        report.to_csv(self.out / "comparison.tsv", sep="\t", index=False)
        print(report.to_string(index=False))
        print(f"PASS {len(report)} table comparisons")


def main(binary, samples, out):
    verify_reference(samples)
    analyzer = Analyzer(samples)
    reader = Comparison(binary, out)
    one = analyzer.get_simulation("one")
    two = analyzer.get_simulation("two")
    reader.statistics(analyzer, one)
    reader.multi_type(two)
    for sim in [one, two]:
        reader.series(sim)
    reader.save()


if __name__ == "__main__":
    main(*map(Path, sys.argv[1:]))
