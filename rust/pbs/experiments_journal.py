"""Reconcile the on-disk ledger with the frozen task set and endpoints."""
import json
from pathlib import Path
import shutil
import sys

from experiments_check import check, root, states

original = Path(sys.argv[2])
before = sys.argv[3] == "before"
reference = check("reference", "compare", original)
assert [g["n"] for g in reference["groups"]] == [3, 3, 3]
shutil.copytree(original, root)
assert check("relocated", "compare", root) == reference

# Keep raw evidence intact. Add a copied, unattributed directory to our sandbox.
shutil.copytree(root / "tasks/c001-r002", root / "tasks/unassigned")
if before:
    assert check("unassigned", "compare", root) == reference
    print("Confirmed unassigned task was invisible to final comparison.")
else:
    check("unassigned", "compare", root, fail="unassigned")
    check("prevent-resume", "resume", root, fail="unassigned")
    print("Blocked comparison and scheduling with unassigned task.")

# Synthesize one inconsistent label in an isolated single-attempt copy.
copy = Path("label")
copy.mkdir()
for name in ["experiment.id", "plan.json"]:
    shutil.copyfile(original / name, copy / name)
source = Path("tasks/c001-r001/attempt-1")
shutil.copytree(original / source, copy / source)
assert states(check("valid", "status", copy))["c001-r001"] == "partial"
receipt = copy / source / "result.json"
event = json.loads(receipt.read_text())
event["state"] = "completed"
receipt.write_text(json.dumps(event))
if before:
    assert states(check("inconsistent", "status", copy))["c001-r001"] == "completed"
    print("Confirmed partial request for step 2 reported complete at target 4.")
else:
    check("inconsistent", "status", copy, fail="terminal state")
    check("block-contrast", "compare", copy, "--partial", fail="terminal state")
    print("Inconsistent terminal state rejected before reporting or summarizing.")
assert check("unchanged", "compare", original) == reference
