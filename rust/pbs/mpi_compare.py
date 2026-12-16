"""Check the 108-body state-only case and report C++ MPI disagreements."""
import csv
from pathlib import Path
import sys
from statistics import mean, stdev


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
    from mpi_output import coordinates
    native = coordinates(root / "shards/PDB/0_0.cif")
    original = coordinates(root / "rank1/PDB/0_0.cif")
    assert native[:2] == original[:2] and len(native[2]) == len(original[2])
    assert sorted(native[2]) == sorted(original[2]), "initial CIF site or particle mismatch"
    print("one-rank CIF initial rows match by particle ID and site")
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


def ensemble(root):
    """Paired, descriptive diagnostics. No equality assumption for C++ MPI."""
    groups = {name: [] for name in ("serial", "rank1", "rank2", "rank4")}
    with (root / "summary.csv").open("w", newline="") as output:
        table = csv.writer(output)
        table.writerow(["seed", "group", "final_total", "final_second_state", "first_population_error", "histogram_mismatches"])
        for seed in range(201, 217):
            path = root / str(seed)
            for name, samples in groups.items():
                folder = path / name
                if name != "serial":
                    assert (folder / "DATA/initial_crds.xyz").read_bytes() == (
                        path / "serial/initial_crds.xyz"
                    ).read_bytes()
                    folder /= "mergeOUT"
                rows = counts(folder / "copy_numbers_time.dat")
                assert rows[0] == (108, 0)
                totals = list(map(sum, rows))
                first = next((5*i for i, n in enumerate(totals) if n != 108), None)
                hist = histogram(folder / "histogram_complexes_time.dat")
                mismatches = sum(a != b for a, b in zip(totals, hist))
                if name == "serial":
                    assert first is None and not mismatches
                table.writerow([seed, name, totals[-1], rows[-1][1], first, mismatches])
                samples.append((totals[-1], rows[-1][1], first is not None))
    assert len({row[1] for row in groups["serial"]}) > 1
    for name, samples in groups.items():
        total, second, changed = zip(*samples)
        print(name, "nonconserving", sum(changed), "of", len(total),
              "total range", min(total), max(total),
              "second state mean", mean(second), "SE", stdev(second)/len(total)**0.5)


if __name__ == "__main__":
    base = Path(sys.argv[1])
    if sys.argv[2:] == ["--ensemble"]:
        ensemble(base / "ensemble")
    else:
        compare(base)
