"""Check that the frozen revisions and PBS records survive in the branch history."""
from collections import Counter
from itertools import groupby
from pathlib import Path
import subprocess
import sys

stage = Path(__file__).resolve().parents[1]
rust = stage.parents[1]
sys.path.insert(0, str(rust/"tools"))
from check_scheduling import order, queues, read

candidate = "a83097922c79c07b24170c99dc6419d4c9f94691"


def history(scripts):
    def git(*args):
        return subprocess.check_output(["git", *args], cwd=rust.parent, text=True).strip()

    points = [
        "8159fc90acb159941f596a2b47c04492925f24e6",  # Original reference
        "8cb8205912e81cf8db6cc6a3fd887e3af8d7b285",  # #222 driver
        "f9b5e3c25949b6484a99b0d8f18238f28d7f6d5b",  # 9ga
        "e3ef77584b45738c9e1bd97c50298064e72bfbf0",  # 9gb
        "3bb953ac281d9c388709046b3db796500ab0fd4e",  # #237
        "59ecc369003abc0f2a907ec321ad5c788426f3d7",  # Last solver change
        "05504b516fdcca9b01a89c4268f24fd2f510334f",  # Test-only grid export
        candidate,
        "e4f71b4221c447bfd8e2cd18dc523e897a785488",  # Plane inputs
    ]
    for commit in points:
        git("merge-base", "--is-ancestor", commit, "HEAD")
    assert git("rev-parse", points[4]+"^") == "ba2eccee31ee90d0bb25162891cff50b035375de"
    assert git("log", "-1", "--format=%H", candidate, "--", "rust/src") == points[6]
    git("diff", "--exit-code", "--quiet", candidate, "HEAD", "--", "Cargo.toml", "Cargo.lock",
        "rust/Cargo.toml", "rust/src", "rust/tests", "rust/examples", "rust/mpi/src",
        "rust/rayon/src", "rust/hybrid/src", *sorted(scripts))
    print(len(points), "historical commits present,", len(scripts), "candidate scripts unchanged")


def records():
    selected, seen, scripts = [], set(), set()
    for sub in ("", "threads", "chains", "hybrid", "attempts", "absent"):
        jobs = read(stage/sub/"queue.tsv")
        receipts = read(stage/sub/"receipts.tsv")
        assert len(jobs) == len(receipts)
        for job, receipt in zip(jobs, receipts):
            assert job["job"] not in seen
            seen.add(job["job"])
            assert all(job[k] == receipt[k] for k in ("job", "queue", "test"))
            assert receipt["state"] == "F" and receipt["ended"] != "-"
            scripts.add(job["script"])
            if sub not in ("attempts", "absent"):
                selected.append(receipt)
    assert len(seen) == 314 and len(selected) == 272
    assert Counter(r["exit"] for r in selected) == {"0": 260, "1": 12}
    assert Counter(r["queue"] for r in selected) == {"maggard": 117, "capybara": 103, "craven": 52}
    print("314 attempts, 272 retained, 260 exit 0 and 12 exit 1")
    return seen, scripts


def support(seen):
    extra = {}
    for sub in ("archive", "offset", "review"):
        jobs, receipts = (read(stage/sub/name) for name in ("queue.tsv", "receipts.tsv"))
        assert len(jobs) == len(receipts)
        for job, receipt in zip(jobs, receipts):
            key = job["job"]
            assert key not in seen and key not in extra
            assert all(job[k] == receipt[k] for k in ("job", "queue", "test"))
            assert receipt["state"] == "F" and receipt["ended"] != "-"
            assert receipt["exit"] == ("1" if key == "319300" else "0")
            log = (stage/sub/(job["test"]+".log.txt")).read_text().splitlines()
            assert log[-1] == "exit="+receipt["exit"]
            extra[key] = job
    assert len(extra) == 15 and "319300" in extra
    observations = read(stage/"scheduling/support.tsv")
    for key, group in groupby(observations, key=lambda r: r["job"]):
        rows = list(group)
        job = extra.pop(key)
        assert len(rows) == 5 and {r["queue"] for r in rows} == queues
        for row in rows:
            assert row["test"] == job["test"] and row["selected"] == job["queue"]
            assert row["requested_nodes"] == "1"
            expected = "resource-match" if int(row["eligible_nodes"]) else "insufficient"
            assert row["eligibility"] == ("prior-start-failures" if row["queue"] == "zeke" else expected)
        possible = [r for r in rows if r["eligibility"] == "resource-match"]
        chosen, = [r for r in possible if r["queue"] == job["queue"]]
        assert order(chosen) == min(map(order, possible))
    assert not extra and len(observations) == 75
    print("15 supporting jobs, 75 queue observations, initial collector 319300 retained as exit 1")


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 1:
        raise SystemExit("use python3 -B check.py in the recorded maintenance checkout")
    seen, scripts = records()
    support(seen)
    history(scripts)
