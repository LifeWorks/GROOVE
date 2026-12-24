"""Verify two competing catalytic partners under repartitioning and rate edits."""
import csv
from pathlib import Path
import sys
import domain_catalytic as rates

# D has the opposite endpoint order to B. Each of the two free changes
# appears only once. The two products have different chances of using it.
CHANCES = {"": (.85, .10), "pause": (0., 0.), "force": (1., 1.),
           "inverse": (.25, .90), "back": (.85, .10)}


def products(stage, label):
    result = []
    for i, state in enumerate("LH"):
        a = f"A(x~{state})"
        left, right = ("D(x)", a) if i else (a, "D(x)")
        bound = left.replace(")", "!1)") + "." + right.replace(")", "!1)")
        chance = CHANCES[stage][i]
        text = f"""    {left} + {right} <-> {bound}
    onRate3Dka=1e8
    offRatekb={(1-chance)*1e10:.0f}
    kcat={chance*1e10:.0f}
"""
        if not stage:
            text += f"""    coupledRxnLabel=change{state}
    sigma={1.5 if i else 1}
    observeLabel={label}
"""
        result.append(text)
    return "\n".join(result)


def prepare(root, directory):
    rates.prepare(root, directory)
    inputs = root / "input"
    template = (inputs / "B.mol").read_text()
    (inputs / "D.mol").write_text(template.replace("Name = B", "Name = D"))
    for name in rates.groups:
        path = inputs / f"{name}.txt"
        coords = path.read_text().splitlines()
        assert len(coords) == 8
        coords[6:] = [line.replace("COM    B", "COM    D") for line in coords[6:]]
        path.write_text("\n".join(coords) + "\n")
        for stage in CHANCES:
            suffix = "-" + stage if stage else ""
            path = inputs / f"{name}{suffix}.inp"
            text = path.read_text().replace("B:4", "B:2\n    D:2")
            label = "combined" if name == "shared" else "pairs"
            path.write_text(text.replace("end reactions", products(stage, label) + "end reactions"))


def check(root, reader):
    path = root / "partners.tsv"
    with path.open("w") as out:
        rates.check(root, reader, out, other=CHANCES)
    with path.open() as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    assert len(rows) == len(rates.groups)*len(rates.layouts)*len(rates.seeds)
    for name in rates.groups:
        direct = [r for r in rows if r["variant"] == name and r["case"] == "multi"]
        total = lambda field: sum(int(r[field]) for r in direct)
        for outcome in ("coupled", "breaks"):
            assert 0 < total("other_"+outcome) < total(outcome)
        assert total("free") > 0 and total("history") > 0
        print(name, "coupled after B", total("coupled")-total("other_coupled"),
              "coupled after D", total("other_coupled"), "free", total("free"))


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    {"prepare": prepare, "check": check}[sys.argv[1]](*map(Path, sys.argv[2:]))
