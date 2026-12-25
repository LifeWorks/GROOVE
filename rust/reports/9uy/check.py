"""Check initial, occupied, serial, and changed-owner binding returns."""
import csv
from itertools import product
from pathlib import Path

reports = Path(__file__).resolve().parent.parent


def rows(stage, shape):
    with (reports/stage/(shape+".tsv")).open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


def keys(late):
    return product(("two","mixed","state"),("joint","ab" if late else "ac","cb"),("0","1"))


def serial(stage, shape):
    data = rows(stage,shape)
    late = stage == "9ux"
    required = {(p,o,c,str(s)) for (p,o,c),s in product(keys(late),(1,17,123))}
    assert len(data) == len(required)
    for r in data:
        required.remove(tuple(r[k] for k in ("profile","order","cut","seed")))
        assert r["boundary"] == shape and len(r["native"]) == 64
        assert r["before"] == r["added"] and r["free"] == "0"
        assert r["original"] == ("ok" if r["cut"] == "0" else "-")
        checks = [r[k] for k in r if k.startswith(("n_","s_","cpp_"))]
        assert len(checks) == 17 and all(v == "ok" for v in checks)
        if late:
            assert r["before"] == "0"
            assert len(r["AB"]) == 4-int(r["cut"]) and r["AB"][0] == "0"
            assert set(r["AB"]) <= set("01")
            if (r["cut"],r["seed"]) == ("0","123"):
                assert r["AB"] == "0111"
    assert not required
    print(stage,shape,len(data),sum(r["cut"]=="0" for r in data),7*len(data),7*len(data),
          3*len(data),*(sum(int(r[k]) for r in data) for k in ("before","held","last")),
          "-", "-", "-", sep="\t")


def owners(stage,shape):
    data = rows(stage,shape)
    late = stage == "9uy"
    parts = ("one","four","first","second","held","split","off","free","held_many","on","last","advanced","tail")
    index = {(r["profile"],r["order"],r["cut"],r["part"]):r for r in data}
    assert len(data) == len(index) == 234
    assert all(r["shape"] == shape and len(r["trace"]) == 1+int(r["end"])-int(r["start"]) for r in data)
    before = held = last = releases = cross = 0
    for p,o,c in keys(late):
        pos = {k:index[p,o,c,k] for k in parts}
        for a,b in (("one","four"),("held","split"),("free","held_many"),("last","advanced")):
            for k in ("bonds","trace","associations","releases",*list(data[0])[-7:]):
                assert pos[a][k] == pos[b][k]
        for k in ("first","second","off","on"):
            assert pos[k]["start"] == pos[k]["end"]
            assert not any(int(pos[k][x]) for x in ("associations","releases","migrated","cross"))
        assert pos["one"]["trace"][-1] == pos["first"]["trace"] == pos["second"]["trace"] == pos["held"]["trace"][0]
        assert pos["held"]["trace"][-1] == pos["off"]["trace"] == pos["free"]["trace"][0]
        assert pos["free"]["trace"][-1] == pos["on"]["trace"] == pos["last"]["trace"][0] == "0"
        assert pos["last"]["trace"][2:] == pos["tail"]["trace"]
        if late and c == "0":
            assert pos["held"]["trace"] == "0111"
        before += int(pos["first"]["trace"])
        held += int(pos["off"]["trace"])
        last += int(pos["last"]["trace"][-1])
        releases += int(pos["free"]["releases"])
        cross += sum(int(pos[k]["cross"]) for k in ("four","split","held_many","advanced"))
    assert held == releases
    print(stage,shape,18,9,"-","-","-",before,held,last,len(data),
          sum(len(r["trace"]) for r in data),cross,sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    print("stage\tshape\tpaths\tfresh\tnative\tserial\tcpp\tbefore\theld\tlast\tsegments\tframes\tcross")
    for stage,shape in product(("9uv","9uw","9ux","9uy"), ("box","sphere")):
        (serial if stage in ("9uv","9ux") else owners)(stage,shape)
