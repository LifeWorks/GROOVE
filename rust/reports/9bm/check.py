"""Check both cluster case sets and the additional low-rate controls."""
import csv
from pathlib import Path

base = Path(__file__).resolve().parent
fixtures = base.parents[1]/"tests/fixtures"
with (base/"cluster.tsv").open() as f:
    rows = list(csv.DictReader(f, delimiter="\t"))
cases = {p.stem for p in (fixtures/"explicit_plane").glob("*.case")}
cases.update({x+"-retry" for x in cases if x.endswith(("plane_held","chain_held"))})
assert len(cases)==42
cases.update("sphere-"+p.stem for p in (fixtures/"rotate_sphere").glob("*.case"))
assert len(rows)==len(cases)==51 and {r["case"] for r in rows}==cases
for row in rows:
    assert row["result"]=="same" and row["native"]=="1"
    assert row["xyz"]==row["count"]==row["rng"]=="-"
print("42 explicit membrane and 9 sphere trajectories with 51 native splits")
