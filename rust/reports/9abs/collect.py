"""Check the existing C++ boundary and ownership evidence without running a solver."""
import csv
import math
from pathlib import Path

HERE = Path(__file__).resolve().parent
PBS = HERE.parents[2] / "target" / "pbs"


def folder(job):
    directory = PBS / f"{job}.bcm11"
    assert (directory / "job.log").read_text().rstrip().endswith("exit=0")
    return directory


def centers(path):
    rows = (path / "DATA/trajectory.xyz").read_text().splitlines()
    assert len(rows) % 10 == 0
    result = {}
    for idx in range(0, len(rows), 10):
        assert rows[idx] == "8"
        step = int(rows[idx + 1].split()[-1])
        assert rows[idx + 2].split()[0] == "clat"
        point = tuple(map(float, rows[idx + 2].split()[1:]))
        if step in result:
            assert step == 10 and result[step] == point
        result[step] = point
    return result


def compare_walls():
    previous, corrected = folder(312172), folder(315649)
    with (HERE / "walls.tsv").open("w") as out:
        print("case", "start_nm", "step", "old_x_nm", "old_radius_nm", "fixed_x_nm",
              "fixed_radius_nm", "rng_equal", "exterior", sep="\t", file=out)
        for i, radius in enumerate((450, 430, 405, 402)):
            case = f"outside{i}"
            src = previous / case
            dest = corrected / "results" / case / "original"
            old, fixed = centers(src), centers(dest)
            assert sorted(old) == list(range(11)) and old[0][0] == radius
            assert sorted(fixed) == list(range(2, 11))
            with (dest / "DATA/copy_numbers_time.dat").open() as stream:
                counts = list(csv.reader(stream))[1:]
                assert len(counts) >= 10
                assert all(list(map(int, row[1:])) == [1]*7 + [0]*14 for row in counts)
            for step, point in fixed.items():
                assert math.hypot(*point) >= 400
                rng = f"RESTARTS/rng_state{step}"
                assert (src / rng).read_bytes() == (dest / rng).read_bytes()
                print(case, radius, step, old[step][0], math.hypot(*old[step]),
                      point[0], math.hypot(*point), 1, 1, sep="\t", file=out)
            if radius == 402:
                assert [s for s, p in old.items() if math.hypot(*p) < 400] == [2, 7, 8, 10]
                assert fixed[2][0] == 400.090542


def compare_owners():
    baseline, runs = folder(312279), folder(312261)
    for n in (1, 2, 4):
        src = baseline / f"rank{n}" / "ownership.csv"
        data = src.read_text()
        rows = list(csv.DictReader(data.splitlines()))
        assert [int(r["step"]) for r in rows] == list(range(41))
        assert all(r["unique"] == "108" and r["missing"] == "[]" for r in rows)
        if n == 4:
            assert rows[1]["duplicates"] == "[65, 77]" and rows[40]["centers"] == "124"
        else:
            assert all(r["centers"] == "108" for r in rows)
        (HERE / f"rank{n}.csv").write_text(data)
    results = (runs / "ensemble/summary.csv").read_text()
    rows = list(csv.DictReader(results.splitlines()))
    for n in (1, 2, 4):
        group = [r for r in rows if r["group"] == f"rank{n}"]
        assert len(group) == 16
        assert sum(bool(r["first_population_error"]) for r in group) == (15 if n == 4 else 0)
    (HERE / "ensemble.csv").write_text(results)


if __name__ == "__main__":
    compare_walls()
    compare_owners()
