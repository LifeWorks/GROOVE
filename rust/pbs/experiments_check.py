"""Exercise the frozen nine identities. Run in a new PBS job directory."""
from pathlib import Path
import json
import subprocess
import sys
import time

cli = Path(sys.argv[1]).resolve()
root = Path("study")
log = Path("checks")
log.mkdir()


def cmd(*args):
    return [str(cli), "experiment", *map(str, args)]


def check(label, *args, fail=None):
    print(label, *args, flush=True)
    call = cmd(*args)
    (log / (label + ".argv.json")).write_text(json.dumps(call))
    r = subprocess.run(call, capture_output=True, text=True, timeout=60)
    (log / (label + ".stdout")).write_text(r.stdout)
    (log / (label + ".stderr")).write_text(r.stderr)
    if fail is not None:
        assert r.returncode and fail in r.stderr, (r.returncode, r.stderr)
        return
    assert not r.returncode, (r.returncode, r.stderr)
    return json.loads(r.stdout)


def states(doc):
    return {t["task"]: t["state"] for t in doc["tasks"]}


def selected(directory, task):
    return next(t for t in directory["tasks"] if t["task"] == task)


def exercise():
    first, second, third = "c001-r001", "c002-r002", "c003-r003"
    check("over-budget", "run", "plan.json", "--out", root, "--jobs", 3, fail="limit")
    assert not root.exists()
    split = check("partial", "run", "plan.json", "--out", root, "--task", first, "--until", 2)
    assert states(split)[first] == "partial"
    check("used", "run", "plan.json", "--out", root, fail="exists")
    check("invalid-continuation", "continue", root, "--task", first, "--until", 2, fail="later")
    check("failed", "resume", root, "--task", second, "--executable", "./absent", fail=second)
    before = check("after-failure", "status", root)
    assert states(before)[second] == "failed"
    # A blocking program exercises the same manager without changing the deck.
    sleeper = Path("delay").resolve()
    sleeper.write_text("#!/bin/sh\nexec sleep 45\n")
    sleeper.chmod(0o700)
    with (log / "cancel.stdout").open("w") as out, (log / "cancel.stderr").open("w") as err:
        p = subprocess.Popen(cmd("resume", root, "--task", third, "--executable", sleeper),
                             stdout=out, stderr=err)
        for _ in range(300):
            produced = list((root / "tasks" / third).glob("attempt-*/3/run.json"))
            if produced and json.loads(produced[0].read_text()).get("child_pid"):
                break
            assert p.poll() is None, (log / "cancel.stderr").read_text()
            time.sleep(.05)
        else:
            raise RuntimeError("no live child receipt")
        assert states(check("watch", "status", root))[third] == "running"
        check("duplicate-writer", "resume", root, fail="active writer")
        check("stop", "stop", root)
        assert p.wait(timeout=10) != 0
    stopped = check("after-stop", "status", root)
    assert states(stopped)[third] == "cancelled"
    progress = check("resume", "resume", root, "--jobs", 2)
    assert list(states(progress).values()).count("completed") == 6
    assert check("resume-again", "resume", root) == progress
    continued = check("continue", "continue", root, "--task", first, "--until", 4)
    assert states(continued)[first] == "completed"
    assert selected(continued, first)["attempts"][-1]["result"]["receipt"]["stream"] == "native_checkpoint"
    check("retry-second", "retry", root, "--task", second)
    check("retry-third", "retry", root, "--task", third)
    check("retry-completed", "retry", root, "--task", second, fail="requires")
    data = check("replay", "replay", root, "--task", first)
    assert set(states(data).values()) == {"completed"}
    assert [t["seed"] for t in data["tasks"]] == list(range(123, 132))
    assert selected(data, second)["attempts"][0] == selected(before, second)["attempts"][0]
    assert selected(data, third)["attempts"][0] == selected(stopped, third)["attempts"][0]
    parts = [root / a["directory"] / "DATA" for a in selected(data, first)["attempts"]]
    assert (parts[1] / "restart.rsdat").read_bytes() == (parts[2] / "restart.rsdat").read_bytes()
    assert check("resume-final", "resume", root) == data
    print("Nine independent streams. Six pending tasks resumed. Failure, stop, selective retry, native continuation, replay, repeated resume and single writer passed.")


if __name__ == "__main__":
    exercise()
