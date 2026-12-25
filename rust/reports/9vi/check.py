"""Replay three resident point protocols from their small tables."""
import csv
from itertools import product
from pathlib import Path

root = Path(__file__).resolve().parent.parent


def index(stage, file, cols):
    with (root/stage/(file+".tsv")).open() as f:
        rows = list(csv.DictReader(f,delimiter="\t"))
    data = {tuple(r[k] for k in cols.split()):r for r in rows}
    assert len(data)==len(rows)
    return data


def exchange():
    for family,shape in product(("fixed","dynamic"),("box","sphere")):
        file = family+"_"+shape
        data = index("9vh",file,"case seed order")
        cases = ("history","release") if family == "fixed" else ("parent","bound_parent")
        assert set(data)==set(product(cases,("1","2","7","123"),("rate-first","add-first")))
        refused = 0
        for r in data.values():
            checks = [r[k] for k in "native in_counts in_xyz in_rng out_counts out_xyz out_rng".split()]
            if r["result"] == "continued":
                assert float(r["distance"]) > 2 and checks == ["1"]*7
            else:
                assert r["result"] == "overlap" and float(r["distance"]) < 2 and checks == ["-"]*7
                refused += 1
        print("9vh",file,len(data),len(data)-refused,refused,"-","-","-",sep="\t")


def dimer():
    for run in ("normal","fast"):
        data = index("9vg",run,"seed segment")
        totals = [0]*6
        keys = "formed_3d formed_mixed formed_2d broken_3d broken_mixed broken_2d".split()
        assert len(data) == 80
        for seed in ("1","2","3","4","7","11","19","123"):
            def get(name):
                return data[seed,name]
            assert get("first")["poses"] == get("both")["poses"]
            assert len({r["serial"] for (s,_),r in data.items() if s==seed})==1
            for base,peers in (("one",("two","four")),("direct",("many","tail"))):
                for i,key in enumerate(keys):
                    totals[i] += int(get(base)[key])
                for peer in peers:
                    for k in keys+"poses events counts labels".split():
                        assert get(base)[k] == get(peer)[k]
        assert min(totals if run=="fast" else totals[:3]) > 0
        print("9vg",run,len(data),"-","-",sum(totals[:3]),sum(totals[3:]),"-",sep="\t")


def turnover():
    for shape in ("box","sphere"):
        data = index("9vi",shape,"case loss seed part")
        assert len(data) == 156
        births = losses = releases = 0
        for prefix in product(("parent","bound_parent"),("0","1"),("1","17","123")):
            def get(name):
                return data[(*prefix,name)]
            assert get("four")["cd"] == "0111" and int(get("four")["cross"]) > 0
            assert get("tail")["cd"] == "10000"
            ranges = [int(get("one")["issued"]),int(get("middle")["issued"])]
            for batch,keys in enumerate((("one","four"),("middle","distributed","direct"),("tail","hybrid","many"))):
                r = get(keys[0])
                for k in keys[1:]:
                    for col in "cd live issued ranges created removed domains counts".split():
                        assert get(k)[col] == r[col]
                assert r["ranges"] == (",".join(map(str,ranges[:batch])) or "-")
                births += int(r["created"])
                losses += int(r["removed"])
                releases += int(r["releases"])
            for a,b in (("e","re"),("f","ef")):
                for k in ("live","issued","ranges","domains"):
                    assert get(a)[k] == get(b)[k]
            assert int(get("final")["live"]) == int(get("tail")["live"])
        print("9vi",shape,len(data),"-","-",births,releases,losses,sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    print("stage","case","rows","exchange","refused","formed_or_created","released","removed",sep="\t")
    dimer()
    exchange()
    turnover()
