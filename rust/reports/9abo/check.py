"""Replay the status paths of site_switch.pbs without submitting or running a solver."""
import csv
import subprocess
from pathlib import Path

root = Path(__file__).resolve().parents[2]
src = (root / "pbs/site_switch.pbs").read_text().splitlines()
start, term, end = [line for line in src if line.startswith("trap ")]
assert start.endswith(" EXIT") and term == "trap 'exit 143' TERM"
assert end == "trap - EXIT" and src[-1] == 'echo "exit=0"'
assert src[-3].startswith("sha256sum --check")
assert src.index(start) < src.index(term) < src.index(end)
with (root / "reports/9ga/receipts.tsv").open() as f:
    failed = {r["job"] for r in csv.DictReader(f, delimiter="\t") if r["exit"] == "-29"}
assert failed == {"318379", "318452"}
print("path\texit\tlog")
for name, body, expected in [
    ("early_zero", "exit 0", 1),
    ("term_handler", term.split("'")[1], 143),
    ("driver_failure", "exit 7", 7),
    ("manifest_failure", "false", 1),
    ("completed", "\n".join(src[-2:]), 0),
]:
    command = "\n".join(["set -euo pipefail", start, term, body])
    child = subprocess.run(["bash", "-c", command], stdout=subprocess.PIPE, text=True)
    assert child.returncode == expected and child.stdout == f"exit={expected}\n"
    print(name, child.returncode, child.stdout.strip(), sep="\t")
