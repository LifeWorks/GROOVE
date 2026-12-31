"""Test a fresh install using the existing release controls, never the solver."""
import csv
import json
from pathlib import Path
import shutil
import sys

import groove


def fail(op, error):
    try:
        op()
    except error as exc:
        print(type(exc).__name__, str(exc).splitlines()[0])
    else:
        raise AssertionError("expected error")


def read(path):
    return json.loads(Path(path).read_text())


plan = groove.Experiment("plan.json")
study = groove.Experiment("study")
export = groove.Experiment("review")
assert plan.plan == study.plan == export.plan == read("plan.json")
assert set(export.plan["seeds"]) == set(range(123, 132))
plan.plan["seeds"].clear()
assert len(plan.plan["seeds"]) == 9
assert study.status() == export.status() == read("review/status.json")
assert study.compare() == export.compare() == read("review/comparison.json")
rows = study.summary()
assert rows == export.summary() and len(rows) == 15
with Path("review/summary.csv").open(encoding="utf-8", newline="") as f:
    for row, csvrow in zip(rows, csv.DictReader(f), strict=True):
        assert row.keys() == csvrow.keys()
        for k, v in row.items():
            assert v == (float(csvrow[k]) if isinstance(v, float) else
                         int(csvrow[k]) if isinstance(v, int) else csvrow[k])
fail(lambda: groove.Experiment("unknown"), FileNotFoundError)
fail(lambda: groove.Experiment("review/status.json"), ValueError)
fail(plan.status, ValueError)
bad = Path("foreign")
bad.mkdir()
shutil.copyfile("plan.json", bad / "plan.json")
mismatch = read("review/comparison.json")
mismatch["id"] = "foreign"
(bad / "comparison.json").write_text(json.dumps(mismatch))
fail(groove.Experiment(bad).compare, ValueError)
if Path("interrupted").is_dir():
    partial = groove.Experiment("interrupted")
    fail(partial.compare, ValueError)
    assert all(r["difference"] is None and r["percent"] is None for r in partial.summary(partial=True))
    assert partial.compare(partial=True)["groups"][0]["excluded"][0]["reason"] == "interrupted"
assert "pandas" not in sys.modules and "ionerdss" not in sys.modules
print("PASS frozen plan, live and saved status, comparison, summary, exceptions and optional imports")
