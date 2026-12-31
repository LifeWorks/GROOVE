"""Compare raw installed outputs with the nine direct solver controls."""
import csv
import json
import os
from pathlib import Path
import sys


def read(file):
    return json.loads(Path(file).read_bytes())


desktop_job, batch = sys.argv[1], Path(sys.argv[2])
original = Path(sys.argv[3])
plan = read("plan.json")
assert plan["id"] == "4143365cf4542701"
assert read(batch / "environment.json")["package_revision"] == os.environ["REVISION"]
decks = {c["name"]: c for c in plan["conditions"]}
assert len(decks) == 3
files = ["copy_numbers_time.dat", "restart.rsdat", "final_coords.xyz"]
with Path("identities.tsv").open("w", newline="") as out:
    save = csv.writer(out, delimiter="\t", lineterminator="\n")
    save.writerow(["via", "job", "task", "condition", "seed", "step", "version", "revision",
                   "profile", "exit", "exact_counts", "exact_checkpoint", "exact_coordinates"])
    for via, job, directory in [
        ("Studio", desktop_job, Path("study")),
        ("PBS", batch.name, batch / "study"),
        ("Replay", os.environ["PBS_JOBID"], Path("reproduced")),
    ]:
        if via == "Replay":
            status = read("replay.json")
        else:
            status = read(directory.parent / "review/status.json")
        assert status["id"] == plan["id"] and not status["active"]
        assert len(status["tasks"]) == 9
        selected = [t for t in status["tasks"] if t["state"] == "completed"]
        assert len(selected) == (1 if via == "Replay" else 9)
        assert [task["seed"] for task in selected] == list(range(123, 123 + len(selected)))
        for item in selected:
            attempt, = item["attempts"]
            request, evidence = attempt["request"], attempt["result"]
            receipt = evidence["receipt"]
            seed = item["seed"]
            assert request["job_id"] == receipt["job_id"] == job
            assert request["version"] == receipt["groove_version"] == "1.1.0"
            assert request["revision"] == os.environ["REVISION"]
            assert request["jobs"] <= plan["jobs"] == 2
            assert request["until"] == plan["until"] == 4
            assert request["seed"] == receipt["initial_seed"] == receipt["effective_seed"] == seed
            assert receipt["exit"] == 0 and receipt["profile"] == "original"
            assert attempt["state"] == "completed" and receipt["stream"] == "seed"
            reference = original / f"control-{seed}"
            folder = directory / attempt["directory"]
            assert read(folder / "run.json") == receipt
            assert (folder / "output.log").is_file()
            for f in files:
                assert (folder / "DATA" / f).read_bytes() == (reference / f).read_bytes(), (via, seed, f)
            expected = plan["model"]["files"].copy()
            condition = item["condition"]
            for change in decks[condition]["changes"]:
                content = expected[change["file"]]
                assert content.count(change["before"]) == 1
                expected[change["file"]] = content.replace(change["before"], change["value"])
            for name, value in expected.items():
                assert (folder / name).read_bytes() == value.encode(), (via, seed, name)
            save.writerow([via, job, item["task"], condition, seed, request["until"],
                           request["version"], request["revision"], receipt["profile"],
                           receipt["exit"], "yes", "yes", "yes"])
        print("PASS", via, job, len(selected), "trajectories, exact inputs, counts, coordinates and checkpoints")
