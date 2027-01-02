"""Check the two interpretations in the replay guide against retained seed 123 data."""
from pathlib import Path
import csv
import os
import sys


def table(name, delimiter=","):
    with open(name, newline="") as f:
        return list(csv.DictReader(f, delimiter=delimiter))


reference = [r for r in table(Path(os.environ["ref"])/"measurements.csv") if r["task"] == "c001-r001"]
docs = Path(sys.argv[1]).read_text()
assert "monomers + 2 × dimers = 3" in docs and "free c sites + current c–q bonds = 3" in docs
guides = [[int(v) for v in line.split("|")[2].split(",")] for line in docs.splitlines()
          if line.startswith(("| Free ", "| Current c", "| Isolated A", "| A dimers"))]
assert len(guides) == 5
print("time_s free_c_sites free_q_sites cq_bonds A_monomers AA_dimers cumulative_associations")
for s, raw, c, h, b, printed in zip(reference, table("DATA/copy_numbers_time.dat"), table("counts.csv"),
                                   table("composition.csv"), table("DATA/bound_pair_time.dat", "\t"),
                                   zip(*guides, strict=True), strict=True):
    assert s["time_s"] == raw["Time (s)"] == c["Time (s)"] == h["Time (s)"] == b["TIME(s)"]
    assert s["seed"] == "123" and raw["A(c)"] == c["A(c)"]
    v = tuple(map(int, (c["A(c)"], raw["A(q)"], raw["A(c!1).A(q!1)"], h["mono"], h["dimer"])))
    assert v == printed == tuple(int(s[k]) for k in ("free_c_sites","free_q_sites","cq_bonds","A_monomers","AA_dimers"))
    assert v[0]+v[2] == v[1]+v[2] == v[3]+2*v[4] == 3
    assert b["nAssocSuccess"] == s["cumulative_associations"]
    print(s["time_s"], *v, b["nAssocSuccess"])
assert len(reference) == 5 and b["nAssocSuccess"] == "2" and h["dimer"] == "0"
assert [r.split(",")[1] for r in Path("DATA/assoc_dissoc_time.dat").read_text().splitlines()] == ["BOND", "BREAK"] * 2
print("PASS #753 guide, raw samples, composition, site and molecule balances and cumulative events")
