"""Authenticate the four retained copies of the fixed example. No solver invocation."""
import csv
import hashlib
import json
import os
from pathlib import Path


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def read(name):
    with (ref / name).open(newline="") as file:
        return list(csv.DictReader(file))


original, history, ref = (Path(os.environ[name]) for name in ("original", "history", "ref"))
assert sha(original / "SHA256SUMS") == sha(ref / "original.sha256") == "53ab8fa3a84d61156b63b7337f671d1774fb6c0272967ac77cc15f84011c4937"
assert len((ref / "original.sha256").read_text().splitlines()) == 41
for name in ["groups", "tasks", "measurements", "low", "baseline", "high"]:
    assert sha(ref / (name + ".csv")) == sha(original / "analysis" / (name + ".csv"))
for name in ["compare-readback.json", "data-crosscheck.csv"]:
    assert sha(ref / name) == sha(original / "records" / name)
assert sha(original / "review/plan.json") == "5c78276d8ac3dbadbcfe3e124f52f7e47b2084d263b351bdb06c90bbb2f5d210"
assert sha(ref / "measurements.csv") == "2174bc1562d5b598e9da732581e55665d4dceb5134336b6bbd8883801256663e"
assert sha(ref / "groups.csv") == "b4e142ccbfd581b1948869afb566840454d86e630bf46b42271a8e44e08d4089"
assert sha(ref / "tasks.csv") == "bccd3adcba4fe6050fcd3312e83b1bf096c6f24fff74754df6c156bb10665cc4"
status = json.loads((original / "review/status.json").read_bytes())
assert status["id"] == "4143365cf4542701" and len(status["tasks"]) == 9
manifest = read("data-crosscheck.csv")
assert len(manifest) == 180
for i, (entry, task) in enumerate(zip(status["tasks"], read("tasks.csv"), strict=True)):
    name = f"c{i//3+1:03}-r{i%3+1:03}"
    seed, group = 123+i, ["low", "baseline", "high"][i//3]
    assert name == entry["task"] == task["task"] and entry["state"] == "completed"
    assert seed == entry["seed"] == int(task["seed"]) and entry["condition"] == group == task["condition"]
    attempt, = entry["attempts"]
    assert attempt["request"]["until"] == 4 and attempt["result"]["checkpoint_id"] == task["checkpoint_id"]
    targets = [t for t in manifest if t["task"] == name]
    assert all(t["condition"] == group and int(t["seed"]) == seed for t in targets)
    expected = {t["DATA_path"]: t["common_sha256_382242_382232_382175"] for t in targets}
    assert len(expected) == 20 and expected["copy_numbers_time.dat"] == task["counts_sha256"]
    assert expected["restart.rsdat"] == task["checkpoint_sha256"]
    sources = [original, history/"382242.bcm11", history/"382232.bcm11/installed/experiments"]
    paths = [p/"study"/attempt["directory"]/"DATA" for p in sources]
    for data in [*paths, history/"382175.bcm11"/f"control-{seed}"]:
        actual = {p.relative_to(data).as_posix(): sha(p) for p in data.rglob("*") if p.is_file()}
        assert actual == expected, (data, actual.items() ^ expected.items())
    print(name, group, seed, task["checkpoint_id"], "4 x 20 DATA OK")
print("PASS 41 items, five pinned inputs and 180 DATA per copy across 382242, 382232, 382175 and retained study")
