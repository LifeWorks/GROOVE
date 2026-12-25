"""Verify return coverage for serial, held, and changed-owner rate edits."""
import csv
from itertools import product, permutations
from pathlib import Path

root = Path(__file__).resolve().parent
orders = list(map("".join, permutations("bcf")))
directions = ("one","zero","back")


def table(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def serial(path, directions, held):
    names = {f"{d}-{k}-{s}-{i}" for d,k,s,i in product(directions, orders, ("bind","switch","both"), (1,123))
             if not held or (s,i) == ("bind",123)}
    status = table(path/"status.tsv")
    assert {r["case"] for r in status} == names and all(r["result"] == "-" for r in status)
    stages = ("base","now","advance","fast","finish","return")
    rows = table(path/"stages.tsv")
    result = {(r["case"],r["shared"],r["stage"]): r for r in rows}
    assert len(rows) == len(result) == len(names)*12
    for key, shared, stage in product(names, ("0","1"), stages):
        row = result[key,shared,stage]
        for field in ("bound", "P", "edits", "hits", "associations", "rng"):
            assert row[field] == result[key,"0",stage][field]
        if stage == "return":
            for field in ("native", "text", "rng"):
                assert row[field] == result[key,shared,"finish"][field]
        if held:
            early = stage in stages[:3]
            assert (int(row["bound"]),int(row["P"]),int(row["edits"])) == (early,not early,not early)
    print(path.parent.name if not held else "9uh", "held" if held else directions[0],
          2*len(names), len(rows), *["-"]*4, sep="\t")


def rank(d):
    rows = table(root/(d+".tsv"))
    cases = {f"{d}-{k}-{s}-{i}" for k,s,i in product(("bcf","fcb"),("bind","switch","both"),(1,123))
             if s != "bind" or i == 123}
    stages = (("now",),("one","two","four"),("first","second","third"),("tail","more","final"),("end",))
    index = {(r["case"],r["shared"],r["segment"]):r for r in rows}
    assert len(rows) == len(index) == 220
    for key, shared, group in product(cases, ("0","1"), stages):
        for label in group:
            r = index[key,shared,label]
            for field in ("poses","copies","labels","changes","formed","released"):
                assert r[field] == index[key,shared,group[0]][field]
                if field != "labels":
                    assert r[field] == index[key,"0",label][field]
    print("9ui", d, 2*len(cases), len(rows), sum(int(r["end"])-int(r["first"])+1 for r in rows),
          *(sum(int(r[k]) for r in rows) for k in ("formed","released","cross")), sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    print("stage", "direction", "paths", "segments", "frames", "formed", "released", "cross", sep="\t")
    for d in directions:
        serial(root.parent/"9ug"/d, (d,), False)
    serial(root.parent/"9uh", directions, True)
    for d in directions:
        rank(d)
