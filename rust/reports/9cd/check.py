"""Verify balanced ordered competition and the spherical addition comparisons."""
from pathlib import Path
import csv
from itertools import product

here = Path(__file__).resolve().parent


def load(name):
    with (here / (name + ".tsv")).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


cases = load("candidates")
population = load("population")
assert cases[:-6] == load("../9bo/candidates")
assert population[:-6] == load("../9by/candidates")
assert cases[-6:] == population[-6:]
assert len(cases) == 42 and len(population) == 24
contests = load("contests")
assert len(contests) == 448
assert sum(int(r["winner"]) > 0 for r in contests) == 118
assert sum(int(r["winner"]) > 1 for r in contests) == 26
observed = set()
for r in contests:
    n = int(r["contacts"])
    assert int(r["workers"]) == min(n, int(r["ranks"]) - 1)
    assert 0 <= int(r["winner"]) <= n
    if r["case"] == "fan" and r["step"] == "1":
        assert n == 4 and r["slot"] == "0"
        observed.add((r["seed"],r["mode"]))
assert observed == set(product(("1","123"), ("mpi","hybrid")))
for seed in ("1","123"):
    assert len({r["sha256"] for r in cases[-6:] if r["seed"]==seed}) == 1
    replay = {}
    for r in contests:
        if r["seed"] != seed:
            continue
        key = (r["case"],r["step"],r["slot"])
        outcome = (r["contacts"],r["winner"])
        assert replay.setdefault(key, outcome) == outcome
grid = set(product(("held","cycle","switch"), ("1","17","123","832"), ("1","12")))
captures = []
for r in load("sphere_add"):
    grid.remove((r["mode"],r["seed"],r["copies"]))
    assert all(r[k]=="1" for k in "native in_counts in_xyz in_rng out_counts out_xyz out_rng".split())
    if set(r["partners"]) & set("DE"):
        captures.append(r["partners"])
assert not grid and len(captures)==5 and "....D.E.E." in captures
print("60 unique mode comparisons, 448 contests, 24 spherical splits, 48 serial comparisons")
