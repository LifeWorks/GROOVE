"""Check the isolated suite against the 346934 geometry baseline."""
import csv
from hashlib import sha256
from pathlib import Path

test = Path(__file__).resolve().parent / "review/space.tsv"
assert sha256(test.read_bytes()).hexdigest() == "fa5689b20e86fc624938b25fd49dbfdead2c141d6b81cb1ebbc121bcfda821a8"
with test.open() as f:
    rows = list(csv.DictReader(f, delimiter="\t"))
assert len(rows) == 93
print("ranks\tstep\tparticles\tbodies\tcontacts")
for n in (1, 2, 4, 8, 16):
    for step, contacts in enumerate((5, 3, 5)):
        frame = [r for r in rows if (int(r["ranks"]), int(r["step"])) == (n, step)]
        assert sorted(int(r["rank"]) for r in frame) == list(range(n))
        totals = [sum(int(r[k]) for r in frame) for k in ("particles", "bodies", "contacts")]
        assert totals == [13, 12, contacts]
        print(n, step, *totals, sep="\t")
