"""Reconcile all parent, import, return and exact GSL lookup evidence."""
from collections import defaultdict
import csv
from hashlib import sha256
from pathlib import Path
import sys
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

here = Path(__file__).resolve().parent
reports = here.parent
files = {"restart.dat": "back/restart.dat", "rng_state": "back/rng_state",
         "counts.csv": "resume/copy_numbers_time.dat", "final.xyz": "rs/final_coords.xyz",
         **{f"rng_state{t}": f"rs/RESTARTS/rng_state{t}" for t in range(4, 11)}}


def table(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def capture(job):
    with ZipFile(here/"returns.zip", "x") as saved:
        for row in table(here/"parents.tsv"):
            name = row["case"]
            paths = files if name.startswith("original-") else {
                f"rng_state{t}":f"rs/RESTARTS/rng_state{t}" for t in range(2, 11)}
            for key, path in paths.items():
                data = (job/name/path).read_bytes()
                saved.writestr(ZipInfo(name+"/"+key), data, compress_type=ZIP_DEFLATED)


def grids():
    rows = {}
    for k, path in ((988.19/4, reports/"9fp/rate_988.tsv"), (2500000, reports/"9hs/335805-rows.tsv")):
        for i, line in enumerate(path.read_text().splitlines()):
            rows[k, i] = tuple(map(float, line.split()))
        assert i == 351
    for line in (reports/"9hb/high.tsv").read_text().splitlines():
        if line.startswith("result"):
            _, k, i, r, p, elapsed = line.split()
            assert k == "250000" and float(elapsed) > 0
            rows[int(k), int(i)] = float(r), float(p)
    assert len(rows) == 708
    return rows


def verify_calls(rows, calls):
    values = defaultdict(list)
    for row in calls:
        key = row["case"], row["leg"]
        entries = values[key]
        k, i, r = float(row["k"]), int(row["index"]), float(row["radius"])
        assert int(row["call"]) == len(entries)
        assert rows[2500000, i][0] == r
        if len(entries) % 2:
            assert entries[-1][:2] == (k, i-1)
        if row["value"] == "missing":
            assert k == 250000 and (k, i) not in rows
        else:
            assert rows[k, i] == (r, float(row["value"]))
        entries.append((k, i, row["value"]))
    assert all(len(entries) % 2 == 0 for entries in values.values())
    return values


def review():
    parents = table(here/"parents.tsv")
    assert len(parents) == 32
    calls = verify_calls(grids(), table(here/"requests.tsv"))
    assert len(calls) == 64
    control = table(reports/"9fp/prefixes.tsv")
    original = table(reports/"9fp/timeouts.tsv")
    assert len(control) == len(original) == 16
    with ZipFile(here/"returns.zip") as saved:
        assert len(saved.namelist()) == 16*(len(files)+9)
        print("case\tfiles\tparent_calls\treturn_calls\tmissing")
        for pos, row in enumerate(parents):
            matched = pos < 16
            old = (control if matched else original)[pos % 16]
            name = "-".join(["matched" if matched else "original", old["case"], old["seed"], old["order"]])
            assert row["case"] == name and row["job"] == old["job"]
            assert row["native"] == row["imported"] == "1"
            assert int(row["control_files"]) == (34 if matched or old["case"] == "history" else 0)
            parent, back = (calls[name, leg] for leg in ("parent", "return"))
            assert parent and back
            assert {k for k, _, _ in parent} == ({988.19/4} if matched or old["case"] == "history" else {2500000})
            assert all(p != "missing" for _, _, p in parent)
            missing = [i for _, i, p in back if p == "missing"]
            assert all(p != "missing" for _, _, p in back[:-2])
            assert row["missing"] == (",".join(map(str, missing)) or "-")
            assert int(row["return"]) == (75 if missing else 0)
            if matched:
                assert not missing
                joined = "".join(old[f"edit{i}"] for i in range(4))
                assert sha256(joined.encode()).hexdigest() == row["edits"]
                assert all(row[key] == old[key] for key in ("final", "xyz"))
                states = [saved.read(f"{name}/rng_state{t}") for t in range(2, 11)]
                assert all(len(state) == 5000 for state in states)
                assert sha256(states[-1]).hexdigest() == row["rng"]
                # 9fp recorded the nine import steps, then the seven return steps.
                legs = b"".join(state[:4996] for state in states + states[2:])
                assert sha256(legs).hexdigest() == old["rng"]
            else:
                assert old["edits_sha256"] == row["edits"] and old["final_sha256"] == row["final"]
                data = {key: saved.read(name+"/"+key) for key in files}
                for key, column in (("restart.dat", "restart"), ("rng_state", "generator"), ("final.xyz", "xyz")):
                    assert sha256(data[key]).hexdigest() == row[column]
                assert all(len(data[f"rng_state{t}"]) == 5000 for t in range(4, 11))
                assert sha256(data["rng_state10"]).hexdigest() == row["rng"]
                assert len(list(csv.reader(data["counts.csv"].decode().splitlines()))) == 9
            print(name, row["control_files"], len(parent), len(back), row["missing"], sep="\t")


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) not in (1, 3):
        raise SystemExit("run with no arguments or --capture PBS_DIRECTORY")
    if len(sys.argv) == 3:
        assert sys.argv[1] == "--capture"
        capture(Path(sys.argv[2]))
    review()
