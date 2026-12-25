"""Compare five direct outputs per case with the separate 9qf jobs."""
import csv
from pathlib import Path
import re
from runpy import run_path

BASE = Path(__file__).resolve().parent
workers = run_path(str(BASE.parent/"9lt/check.py"))
reference = run_path(str(BASE.parent/"9qf/check.py"))
FILES = dict(counts="copy_numbers_time.dat", observables="observables_time.dat",
             xyz="trajectory.xyz", last="final_coords.xyz", rng="rng_state")


def verify():
    schedule = list(workers["schedule"](True))
    expected = {reference["key"](r): r for mode in ("slow", "stop") for r in reference["table"](mode)
                if mode == ("slow" if r["seed"] == "123" else "stop")}
    assert set(expected) == reference["EXPECTED"]
    jobs = {}
    with (BASE/"multi_workers.tsv").open() as file:
        for row in csv.DictReader(file, delimiter="\t"):
            seed = row["seed"]
            assert row["mode"] == ("slow" if seed == "123" else "stop")
            branch, order = row["case"].split("-")
            key = (row["first"], row["label"], branch, order, seed)
            case = jobs.setdefault(key, {})
            assert row["part"] not in case
            case[row["part"]] = row
    assert set(jobs) == set(expected)
    pairs = 0
    for key, job in jobs.items():
        assert set(job) == {t[0] for t in schedule}
        for part, engine, step, changes, ref in schedule:
            row = job[part]
            assert (row["engine"], int(row["step"]), int(row["changes"]), row["reference"]) == (
                engine, step, changes, ref)
            assert row["ranks"]+row["threads"]+row["local"] == workers["LAYOUTS"][engine]
            assert int(row["files"]) > 0
            for k in ("full_sha256", "restart_sha256"):
                assert re.fullmatch("[0-9a-f]{64}", row[k])
            if ref != "-":
                assert all(row[k] == job[ref][k] for k in ("files", "full_sha256", "restart_sha256"))
                assert all(row[f] == job[ref][f] for f in FILES.values())
                pairs += 1
        assert job["direct"]["restart_sha256"] == job["tail"]["restart_sha256"]
        for field, file in FILES.items():
            assert expected[key][field] == job["direct"][file] == job["imported"][file], (key, field)
    print("starts\tsegments\tmatched_trees\tdirect_split\tserial_files")
    print(len(jobs), len(jobs)*len(schedule), pairs, len(jobs), len(jobs)*len(FILES), sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    verify()
