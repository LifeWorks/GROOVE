"""Check resident binding products and live IDs from the archived PBS tables."""
import csv
from itertools import product
from pathlib import Path

reports = Path(__file__).resolve().parent.parent


def read(stage, shape, fields):
    with (reports/stage/(shape+".tsv")).open() as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    index = {tuple(r[k] for k in fields):r for r in rows}
    assert len(rows) == len(index)
    return index


def serial(stage, shape, cases, late):
    data = read(stage, shape, ("profile","order","cut","seed"))
    assert set(data) == {(*k,s) for k,s in product(cases,("1","17","123"))}
    for (_,_,cut,_),r in data.items():
        assert r["boundary"] == shape and len(r["native"]) == 64
        checks = [v for k,v in r.items() if k.startswith(("n_","s_"))]
        assert checks == ["ok"]*14
        assert r["original"] == ("ok" if cut == "0" else "-")
        assert int(r["issued"]) == 3+int(r["created"]) == int(r["live"])+int(r["retired"])
        assert int(r["issued"]) >= int(r["issued_cut"]) >= int(r["live_cut"]) >= 2
        assert (r["issued_cut"] == r["live_cut"]) == (cut == "0")
        assert r["before"] == r["added"] and r["free"] == "0"
        if late:
            assert len(r["AB"]) == 4-int(cut) and set(r["AB"]) <= set("01")
            assert r["AB"][0] == r["before"] == "0"
            assert r["AB"][-1] == r["held"]
    return len(data),sum(int(r["before"]) for r in data.values()),sum("1" in r.get("AB","") for r in data.values())


def owners(stage, shape, cases, late):
    data = read(stage, shape, ("profile","order","cut","part"))
    layouts = "one four first second held split off free held_many on last advanced tail".split()
    assert set(data) == {(*k,s) for k,s in product(cases,layouts)}
    for key in cases:
        seg = {k:data[(*key,k)] for k in layouts}
        for r in seg.values():
            assert r["shape"] == shape
            assert len(r["trace"]) == int(r["end"])-int(r["start"])+1
            assert int(r["issued"]) >= int(r["issued_start"])
        for a,b in (("one","four"),("held","split"),("free","held_many"),("last","advanced")):
            for k in ("trace","bonds","associations","releases",*list(seg[a])[-12:]):
                assert seg[a][k] == seg[b][k]
        chain = "four first second split off held_many on advanced".split()
        for a,b in zip(chain,chain[1:]):
            assert seg[a]["end"] == seg[b]["start"]
            for k in ("live","issued"):
                assert seg[a][k] == seg[b][k+"_start"]
        for k in ("first","second","off","on"):
            assert seg[k]["start"] == seg[k]["end"]
            assert all(seg[k][s] == seg[k][s+"_start"] for s in ("live","issued"))
        assert seg["free"]["trace"][-1] == seg["last"]["trace"][0] == "0"
        assert seg["last"]["trace"][2:] == seg["tail"]["trace"]
        assert int(seg["last"]["issued"]) > int(seg["last"]["live"])
        if late and key[-1] == "0":
            assert seg["split"]["trace"] == "0111" and seg["split"]["cross"] == "1"
    return len(data),sum(len(r["trace"]) for r in data.values()),*(
        sum(int(r[k]) for r in data.values()) for k in ("cross","releases","migrated_linked"))


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    print(*"serial owners shape paths retained new_AB segments frames cross releases migrated_linked".split(),sep="\t")
    for left,right,late in (("9vb/fixed","9vc/fixed",False),("9vd","9ve",True)):
        cases = list(product(("two","mixed","state"),("joint","ab" if late else "ac","cb"),("0","2")))
        for shape in ("box","sphere"):
            print(left,right,shape,*serial(left,shape,cases,late),*owners(right,shape,cases,late),sep="\t")
