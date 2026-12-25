"""Small-table replay of both resident contact layouts and their stock controls."""
from collections import Counter
import csv
from itertools import product
from pathlib import Path

root = Path(__file__).resolve().parent.parent


def data(name):
    with (root/(name+".tsv")).open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


def segments(stage, name):
    rows = data(stage+"/"+name)
    index = {(r["seed"], r["reversible"], r["free_first"], r["stage"]): r for r in rows}
    stages = ("cut","solo","double","four","middle","off","many","hybrid","tail","last","parallel")
    keys = set(product(("1","7","19","123"),"01","01"))
    assert set(index) == {k+(s,) for k in keys for s in stages}
    assert len(rows) == len(index) == 176
    for key in keys:
        by = {s:index[key+(s,)] for s in stages}
        assert len({r["serial"] for r in by.values()}) == 1
        for group in (stages[1:5],stages[5:8],stages[8:]):
            assert {by[s]["ranks"] for s in group} == {"1","2","4"}
            for field in ("start","end","max_p","by_a","by_c","by_d","recovered","positions","counts","labels"):
                assert len({by[s][field] for s in group}) == 1
        assert int(by["solo"]["by_c"]) and int(by["solo"]["by_d"])
        assert int(by["off"]["recovered"]) > 4
    assert sum(1+int(r["end"])-int(r["start"]) for r in rows) == 720
    print(stage,name,len(rows),"segments, 720 frames")
    return index


def returns(stage, name):
    rows = data(stage+"/"+name)
    first = {}
    failures = Counter()
    times = {"source":0,"first":0,"both":0,"held":4,"paused":4,"on":6,"late":8}
    expected = {k+(stage,str(t)) for k in product(("1","7","19","123"),"01","01")
                for stage,start in times.items() for t in range(start+1,11)}
    for r in rows:
        key = (r["seed"],r["reversible"],r["free_first"],r["stage"])
        expected.remove(key+(r["step"],))
        assert int(r["start"]) == times[r["stage"]] and r["exit"] == "0"
        assert r["native"]=="1" and float(r["text_error"]) <= 1e-10
        keys = ("state","pose","labels","associations","rng")
        assert all(r["text_"+k]=="1" for k in keys)
        assert (r["stock_pose"]=="1") == (float(r["stock_error"])<=1e-10)
        if not all(r["stock_"+k]=="1" for k in keys):
            failures[key[-1]] += 1
            first.setdefault("-".join(key),r["step"])
    assert not expected
    print(stage,name,len(rows),"frames,",len(rows)-sum(failures.values()),"exact decisions and poses within tolerance",dict(failures))
    return first,failures


def original():
    for name in ("bulk","plane"):
        segments("9vq/stage",name)
        first,errors = returns("9vr",name)
        assert errors == ({"paused":24} if name=="bulk" else {"paused":20,"on":2,"late":2})
        rows = data("9vs/"+name)
        assert len(rows) == 8 and {r["case"]:r["step"] for r in rows} == first
        for r in rows:
            assert r["self"] == r["import_vs_rust"] == r["control_rust"] == "11111"
            assert r["original"] == r["import_vs_cpp"] == "00010" and r["refused"] == "-"
            if r["case"].endswith("paused"):
                assert 0<float(r["survival"])<1 and float(r["distance"]) >= 2
                assert r["control_vs_rust"] == "11111" and r["control_vs_cpp"] == "00010"
            else:
                assert r["control_vs_rust"] == "00010" and r["control_vs_cpp"] == "11111"


if __name__ == "__main__":
    original()
