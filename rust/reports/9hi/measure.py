"""Rebuild the unary rate evidence from native, serial and independent return files."""
import csv
from hashlib import sha256
from io import StringIO
from pathlib import Path
import sys

here = Path(__file__).resolve().parent
solver = "1818eb7e405cb87ac7cfc953ac3e589beb7ee008"
driver = "022859672f2efa99d8333f2a1e40659744498641"
jobs = {"box": 318861, "sphere": 318862, "switch_pair": 318863, "switch_reverse": 318864}
stock = {"switch_pair": 318865, "switch_reverse": 318866}
original = {"switch_pair": 318855, "switch_reverse": 318857}
outputs = ("rng_state", "trajectory.xyz", "copy_numbers_time.dat", "observables_time.dat", "final_coords.xyz")


def read(path, sep="\t"):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter=sep))


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def record(path):
    return sha256("".join(digest(path/name) for name in outputs).encode()).hexdigest()


def state(folder):
    lines = (folder / "restart.rsdat").read_text().splitlines()
    assert lines[0].split()[1] == "44"
    _, version, step, n, _, watermark, bonds, *_ = map(int, lines[1].split())
    ids = [int(r.split()[0]) for r in lines[3:3+n]]
    assert ids == sorted(set(ids)) and all(i < watermark for i in ids)
    return (version, step, n, watermark, bonds, ids)


def observe(folder, r):
    bulk = r["group"] in ("box", "sphere")
    dest = "inr" if r["shape"] == "enter" else "clat"
    series = []
    for part, n in (("middle", 3), ("full", 8)):
        copies, labels = [read(folder / part / name, ",") for name in ("copy_numbers_time.dat", "observables_time.dat")]
        assert len(copies) == len(labels) == n
        if series:
            assert series.pop() == (copies[0], labels[0])
        series.extend(zip(copies, labels))
    for i, (counts, labels) in enumerate(series, 1):
        assert counts["Time (s)"] == labels["Time (s)"]
        if bulk:
            live = int(labels["gain"]) + int(labels["loss"]) - 2
            site = "cqxyzwv"[int(r["shape"])-1]
            if r["variant"] == "1":
                assert int(labels["switch"]) == int(counts[f"A({site}~P)"])
                assert live == int(counts[f"A({site}~U)"]) + int(labels["switch"])
            else:
                assert live == int(counts[f"A({site})"])
            if i == 3:
                assert live == int(r["middle"])
        else:
            first, second = [int(counts[f"{dest}({key})"]) for key in ("td1~P", "td2~A")]
            if r["group"] == "switch_pair":
                assert [int(labels[k]) for k in ("one", "two")] == [first, second]
            else:
                assert int(labels["total"]) == first + second
            assert labels["leg"] == "0"
    if bulk:
        assert int(labels["gain"]) - 2 == int(r["births"])
        assert 2 - int(labels["loss"]) == int(r["losses"])
        return int(labels.get("switch", 0))
    return first + second


def check_case(folder, row):
    current = {name: state(folder/name) for name in ("base", "stage", "middle", "cut", "full")}
    for before, after, version in (("base", "stage", "first"), ("middle", "cut", "edited")):
        assert current[before][1:] == current[after][1:]
        assert current[after][0] == int(row[version])
        header = (folder / after / "restart.dat").read_text()
        assert " BR1 " in header
        assert (" RX1 " in header) == (row["group"] in ("box", "sphere"))
    assert current["cut"][1:3] == (3, int(row["middle"]))
    assert current["full"][1:3] == (10, int(row["final"]))
    for label in ("full", "tail", "staged"):
        assert digest(folder/label/"restart.rsdat") == row["sha256"]
    for reference, cases in [("middle", ["incoming", "first_read"]),
                             ("full", ["marked", "before"]), ("tail", ["restored"])]:
        source = record(folder/reference)
        assert all(record(folder/other) == source for other in cases)
    return [observe(folder, row), digest(folder/"cut/restart.rsdat"), record(folder/"full")]


def check_return(folder):
    def contents(path):
        with (path / "copy_numbers_time.dat").open() as f:
            return list(csv.reader(f))
    expected = contents(folder/"full")
    actual = contents(folder/"back/DATA")
    assert len(expected) == 9
    if len(actual) == 10 and actual[-1] == actual[-2]:
        actual.pop()
    coords = digest(folder/"full/final_coords.xyz") == digest(folder/"back/DATA/final_coords.xyz")
    rng = all((folder/f"full/RESTARTS/rng_state{i}").read_bytes()[:4996] ==
              (folder/f"back/RESTARTS/rng_state{i}").read_bytes()[:4996] for i in range(4, 11))
    return "".join(str(int(test)) for test in (actual == expected, coords, rng))


def table(root):
    grid = StringIO()
    out = csv.writer(grid, delimiter="\t", lineterminator="\n")
    first = True
    for group, job in jobs.items():
        def base(j):
            return root / f"{j}.bcm11"
        current = base(job)
        log = (current/"job.log").read_text().splitlines()
        assert log[:2] == ["Testing "+solver, "Driver "+driver] and log[-1] == "exit=0"
        rows = read(current/"unary_rates.tsv")
        assert len(rows) == 48
        if group in stock:
            other = base(stock[group])
            old = base(original[group])
            stock_log = (other/"job.log").read_text().splitlines()
            assert stock_log[:2] == log[:2] and stock_log[-1] in ("exit=0", "exit=1")
            returned, prior = [read(path/"unary_rates.tsv") for path in (other, old)]
            assert len(returned) == len(prior) == len(rows)
        for i, row in enumerate(rows):
            if first:
                out.writerow(["job", *row, "switches", "cut_sha256", "output_sha256", "stock", "stock_return"])
                first = False
            case = "-".join(row[k] for k in ("shape", "variant", "schedule", "seed"))
            details = check_case(current/case, row)
            controls = ["-", "-"]
            if group in stock:
                assert all(prior[i][k] == row[k] == returned[i][k] for k in row if not k.startswith("cpp_"))
                assert prior[i]["cpp_counts"] == "0" and check_return(old/case) == "111"
                assert check_return(current/case) == "111"
                verdict = check_return(other/case)
                assert verdict == "".join(returned[i][k] for k in ("cpp_counts", "cpp_xyz", "cpp_rng"))
                controls = [stock[group], verdict]
            out.writerow([job, *row.values(), *details, *controls])
    return grid.getvalue()


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 3:
        raise SystemExit("measure.py PBS_ROOT OUTPUT")
    (Path(sys.argv[2]) / "rates.tsv").write_text(table(Path(sys.argv[1]).resolve()))
