"""Read only accounting and completion fields for the jobs in one regression manifest."""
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
        result = subprocess.run(["qstat", "-xf", *keys], text=True, capture_output=True, check=True)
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


def main(path):
    with path.open() as f:
        jobs = list(csv.DictReader(f, delimiter="\t"))
    numbers = [j["job"] for j in jobs]
    assert numbers and len(set(numbers)) == len(numbers)
    assert all(re.fullmatch("[0-9]+", n) for n in numbers)
    rows = query(numbers)
    keys = ["job", "test", "state", "queue", "exit", "limit", "elapsed", "cores", "started", "ended"]
    w = csv.DictWriter(sys.stdout, fieldnames=keys, delimiter="\t", lineterminator="\n")
    w.writeheader()
    for j, r in zip(jobs, rows):
        assert j["queue"] == r["queue"] and r["state"] != "-", (j["job"], r)
        w.writerow({"job": j["job"], "test": j["test"], **r})


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 2:
        raise SystemExit("Usage: python3 -B rust/tools/pbs_receipts.py rust/reports/STAGE/queue.tsv")
    main(Path(sys.argv[1]))
