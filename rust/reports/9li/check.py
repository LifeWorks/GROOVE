"""Validate per-slot identity, transfer direction, cuts and both serial directions."""
from collections import Counter
import csv
from itertools import product
from pathlib import Path
import re

here = Path(__file__).resolve().parent


def rows(path):
    with (here/path).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def tests(stage, job, count):
    log = (here.parent/stage/f"{job}.log.txt").read_text()
    assert log.rstrip().endswith("exit=0")
    assert sum(map(int, re.findall(r"^test result: ok\. (\d+) passed;",log,re.M))) == count


def verify(row):
    mode, order, raw = (row[k] for k in ("mode", "order", "states"))
    assert order == (row["setup"] if len(order) == 4 else "IBCODA")
    assert len(raw) == 11*len(order)
    sequence = [raw[i:i+len(order)] for i in range(0, len(raw), len(order))]
    assert sequence[0] == order
    assert sequence[1] == sequence[2] == sequence[3]
    changes = Counter()
    both = 0
    for step, (a, b) in enumerate(zip(sequence, sequence[1:])):
        active = 0
        for old, new in zip(a, b):
            if old == new:
                continue
            assert old+new in ("AB", "BA", "CD", "DC")
            if mode == "select" and step >= 3:
                assert old in "AD"
            if row["setup"] == "close" and (step <= 2 or mode != "release"):
                assert old not in "AB"
            changes[old] += 1
            active += 1
        both += active > 1
    assert all(changes[k] == int(row[k]) for k in "ABCD")
    marks = [int(row[k]) for k in "one off edit cut tail".split()]
    if row["setup"] == "close":
        assert marks == [2,2,2] + ([0,0] if mode == "release" else [2,2])
    else:
        assert marks == [0]*5
    assert row["native"] == "2"
    assert all(row[k] == "ok" for k in "s1 s2 s3 s6 back3 back6".split())
    assert row["inbound"] == ("ok" if len(order) == 4 else "resident")
    assert all(re.fullmatch("[0-9a-f]{64}", row[k]) for k in "counts labels xyz final rng".split())
    return both


def controls(family, setups, modes):
    sample = rows("review/"+family+".tsv")
    keys = list(product(setups, modes, ("1","2","7","17","123","832")))
    assert [(r["setup"],r["mode"],r["seed"]) for r in sample] == keys
    for setup, mode in product(setups, modes):
        group = [r for r in sample if (r["setup"], r["mode"]) == (setup, mode)]
        multi = sum(map(verify, group))
        print(setup, mode, len(group), *(sum(int(r[k]) for r in group) for k in "ABCD"),
              multi, 2*len(group), 4*len(group), sum(r["inbound"] == "ok" for r in group),
              2*len(group), sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    tests("9lg",346873,11)
    for job, count in ((346877,12), (346878,822), (346879,712)):
        tests("9lh",job,count)
    for case, job in (("BCDA",346880), ("cross",346881)):
        assert "assert len(lines)" in (here/f"{job}.log.txt").read_text()
        assert not rows(case+".tsv")
        for tag, first, last in (("one",0,1),("off",1,3),("direct",3,10),("tail",6,10)):
            xyz = (here/case/(tag+".xyz.txt")).read_text()
            assert list(map(int,re.findall(r"iteration: (\d+)",xyz))) == list(range(first,last+1))
    for name in ("BCDA-open-1","close-release-1"):
        for tag in ("one","edit","cut"):
            prefix = here/"review"/name
            data = (prefix/(tag+".txt")).read_text()
            tx = data.split(" TX1 ")[1].splitlines()[0].split()
            assert tx[2]=="4" and tx[3::3]==tx[4::3]==["x","x","q","q"]
            assert list(map(float,tx[5::3])) == [1.,1.,0.7,0.7]
            assert (prefix/(tag+".bin")).stat().st_size == 5000
    print("setup","mode","runs","A_B","B_A","C_D","D_C","multi","native","serial","imports","returns",sep="\t")
    controls("paired", ("BCDA", "ADCB"), ("open","select"))
    controls("resident", ("cross", "close"), ("open","select","release"))
