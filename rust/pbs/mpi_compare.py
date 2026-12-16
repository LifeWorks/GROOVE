"""Check the 108-body state-only case and report C++ MPI disagreements."""
import csv
from pathlib import Path
import sys


def counts(path):
    with path.open() as stream:
        header, *rows = csv.reader(stream)
    assert header == ["Time (s)", "A(ser~U)", "A(ser~P)"], path
    assert len(rows) == 9, path
    for step, (time, a, b) in enumerate(rows):
        assert abs(float(time) - step * 5e-7) < 1e-14, path
        assert min(int(a), int(b)) >= 0, path
    return [(int(a), int(b)) for _, a, b in rows]


def histogram(path):
    rows = path.read_text().splitlines()
    assert len(rows) == 18, path
    for step, row in enumerate(rows[::2]):
        assert row.startswith("Time (s): "), path
        assert abs(float(row.split()[-1]) - step * 5e-7) < 1e-14, path
    return [int(row.split()[0]) for row in rows[1::2]]


def compare(root):
    serial = root / "serial"
    expected = counts(serial / "copy_numbers_time.dat")
    assert [sum(row) for row in expected] == [108] * 9
    assert histogram(serial / "histogram_complexes_time.dat") == [108] * 9
    for ranks in (1, 2, 4):
        original = root / f"rank{ranks}"
        merged = original / "mergeOUT"
        shards = original / "DATA"
        assert (shards / "initial_crds.xyz").read_bytes() == (
            serial / "initial_crds.xyz"
        ).read_bytes()
        states = counts(merged / "copy_numbers_time.dat")
        partial = [counts(shards / f"copy_numbers_time_{i}.dat") for i in range(ranks)]
        assert states == [
            tuple(map(sum, zip(*per_rank))) for per_rank in zip(*partial)
        ], ranks
        assert states[0] == expected[0] == (108, 0)
        totals = [sum(row) for row in states]
        distribution = histogram(merged / "histogram_complexes_time.dat")
        print(f"ranks={ranks} initial=identical states_equal={sum(a==b for a,b in zip(states,expected))}/9")
        print("C++ MPI totals", totals, "histogram", distribution)
        print("Rust totals", [sum(row) for row in expected])
        if totals != [108] * 9 or distribution != totals:
            print("C++ MPI population discrepancy", ranks)
        if states != expected:
            first = next(i for i, (a, b) in enumerate(zip(states, expected)) if a != b)
            print("first state difference", first * 5, states[first], expected[first])


if __name__ == "__main__":
    compare(Path(sys.argv[1]))
