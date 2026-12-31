"""Check inactive and active attempts on the same experiment, issue #736."""
import json
from pathlib import Path
import subprocess
import sys
import time

from experiments_check import check, cmd, log, root, selected

expected = sys.argv[2]
first, second = "c001-r002", "c001-r003"
sleeper = Path("wait-for-stop").absolute()
sleeper.write_text("#!/bin/sh\nexec sleep 30\n")
sleeper.chmod(0o700)
assert selected(check("lost", "status", root), first)["state"] == "interrupted"
with (log / "watch.stdout").open("w") as out, (log / "watch.stderr").open("w") as err:
    child = subprocess.Popen(cmd("replay", root, "--task", second, "--executable", sleeper),
                             stdout=out, stderr=err)
    try:
        for _ in range(200):
            record = root / "tasks" / second / "attempt-2" / "3" / "run.json"
            if record.exists() and json.loads(record.read_text()).get("child_pid"):
                break
            assert child.poll() is None
            time.sleep(.05)
        else:
            raise AssertionError("no live attempt recorded")
        watching = check("during", "status", root)
        assert watching["active"] and selected(watching, second)["attempts"][-1]["state"] == "running"
        state = selected(watching, first)["state"]
        print("Prior attempt while unrelated replay is active:", state)
        assert state == expected
    finally:
        if child.poll() is None:
            check("stop", "stop", root)
            assert child.wait(timeout=5) != 0

if expected == "interrupted":
    check("no-review", "retry", root, "--task", first, fail="confirm-stopped")
    history = check("reviewed", "retry", root, "--task", first, "--confirm-stopped")
    repaired = selected(history, first)["attempts"]
    assert [a["state"] for a in repaired] == ["interrupted", "completed"]
    assert repaired[1]["request"]["confirmed_stopped"]
    assert selected(history, second)["state"] == "completed"
    assert selected(history, second)["attempts"][-1]["state"] == "cancelled"
    result = check("recovered", "compare", root)
    original = json.loads(Path("original.json").read_text())
    for doc in [result, original]:
        for group in doc["groups"]:
            for obs in group["observations"]:
                del obs["sources"]
    assert result == original
    print("Reviewed replacement kept the old attempt and the original ensemble statistics.")
