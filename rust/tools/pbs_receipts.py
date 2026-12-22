"""Read only accounting and completion fields for the jobs in one regression manifest."""
import argparse
import csv
from pathlib import Path
import re
import subprocess
import sys


def query(numbers):
    # Use the text format so the result does not depend on the site JSON plugin.
    fields = {"job_state": "state", "queue": "queue", "Exit_status": "exit",
              "Resource_List.walltime": "limit", "resources_used.walltime": "elapsed",
              "Resource_List.ncpus": "cores", "stime": "started", "obittime": "ended"}
    rows = {}
    for i in range(0, len(numbers), 30):
        keys = [n + ".bcm11" for n in numbers[i:i+30]]
        result = subprocess.run(["qstat", "-xf", *keys], text=True, stdout=subprocess.PIPE, check=True)
        for line in result.stdout.splitlines():
            if line.startswith("Job Id: "):
                label = line.split()[-1]
                assert label in keys and label not in rows
                row = rows[label] = dict.fromkeys(fields.values(), "-")
            elif line.startswith("    ") and " = " in line:
                field, value = line.strip().split(" = ", 1)
                if field in fields:
                    row[fields[field]] = value.strip()
    return [rows[n+".bcm11"] for n in numbers]


def main(path, previous=None):
    with path.open() as f:
        jobs = list(csv.DictReader(f, delimiter="\t"))
    numbers = [j["job"] for j in jobs]
    assert numbers and len(set(numbers)) == len(numbers)
    assert all(re.fullmatch("[0-9]+", n) for n in numbers)
    keys = ["job", "test", "state", "queue", "exit", "limit", "elapsed", "cores", "started", "ended"]
    # Job history on Kodiak expires while a large suite is still running.
    # Retain complete records for this manifest and refresh the rest.
    cache = {}
    if previous is not None:
        with previous.open() as f:
            reader = csv.DictReader(f, delimiter="\t")
            assert reader.fieldnames == keys
            prior = list(reader)
        assert len(prior) <= len(jobs)
        for entry, row in zip(jobs, prior):
            assert all(entry[field] == row[field] for field in ("job", "test", "queue"))
            if row["state"] == "F" and row["ended"] != "-" and re.fullmatch(r"-?\d+", row["exit"]):
                cache[row["job"]] = row
    pending = [n for n in numbers if n not in cache]
    cache.update(zip(pending, query(pending)))
    w = csv.DictWriter(sys.stdout, fieldnames=keys, delimiter="\t", lineterminator="\n")
    w.writeheader()
    for j in jobs:
        r = cache[j["job"]]
        assert j["queue"] == r["queue"] and r["state"] != "-", (j["job"], r)
        w.writerow({"job": j["job"], "test": j["test"], **r})


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Run without -O")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("manifest", type=Path)
    parser.add_argument("--previous", type=Path, help="prior output for the same tasks in the same order")
    args = parser.parse_args()
    main(args.manifest, args.previous)
