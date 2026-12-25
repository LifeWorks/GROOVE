"""Apply the 9lt worker schedule to the mixed 9om start list."""
import csv
from pathlib import Path
import re
from runpy import run_path

BASE = Path(__file__).resolve().parent
workers = run_path(str(BASE.parent/"9lt/check.py"))
initial = run_path(str(BASE.parent/"9om/check.py"))


def verify():
    schedule = list(workers["schedule"](True))
    jobs = {}
    with (BASE/"multi_workers.tsv").open() as file:
        for row in csv.DictReader(file, delimiter="\t"):
            assert row["first"] == "initial"
            seed = row["seed"]
            assert row["mode"] == ("stop" if seed == "17" else "slow")
            key = (row["case"], row["label"], seed)
            case = jobs.setdefault(key, {})
            assert row["part"] not in case
            case[row["part"]] = row
    assert set(jobs) == {k for k in initial["KEYS"] if k[2] in ("17", "123")}
    pairs = 0
    for job in jobs.values():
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
                pairs += 1
        assert job["direct"]["restart_sha256"] == job["tail"]["restart_sha256"]
    print("starts\tsegments\tmatched_trees\tdirect_split")
    print(len(jobs), len(jobs)*len(schedule), pairs, len(jobs), sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    verify()
