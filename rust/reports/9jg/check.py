"""Count track changes from occupancy, keeping free intervals and exact comparisons."""
from collections import Counter
import csv
from itertools import product
from pathlib import Path

here = Path(__file__).resolve().parent


def table(name):
    with (here/(name+".tsv")).open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


def check():
    rows = table("tracks")
    assert len(rows) == 192 and len(table("335979-prefix")) == 128
    assert (here/"tracks.tsv").read_bytes().startswith((here/"335979-prefix.tsv").read_bytes())
    for expected, r, q in zip(("1","0"), table("receipts"), table("queue")):
        assert all(r[k] == q[k] for k in ("job","test","queue"))
        assert r["state"] == "F" and r["exit"] == expected
        assert (here/(r["job"]+".log.txt")).read_text().rstrip().endswith("exit="+expected)
    orders = ("ARB","RAB","BRAS","BSRA")
    all_keys = product(orders,("y","z","diagonal"),("1e7","1e9"),("1","2","7","17","123","832","29","83"))
    results = {o:Counter() for o in orders}
    for (order,axis,rate,seed),r in zip(all_keys,rows):
        assert list(r.values())[:4] == [order,axis,rate,seed]
        assert r["xyz"] == r["rng"] == "-"
        assert r["native"] == r["from_cpp"] == r["to_cpp"] == "1"
        assert int(r["step"]) == (3 if seed in ("1","17","123","29") else 8)
        assert 0 <= float(r["rust_nm"]) <= 2e-6 and r["cpp_nm"] == r["rust_nm"]
        trace = r["cpp"]
        assert len(trace) == 33 and trace == r["rust"] and trace[0] == "."
        assert set(trace) <= (set(order)-{"B"}) | {"."}
        changes, last = [], 0
        for t,who in enumerate(trace):
            if who == ".":
                continue
            if last and who != trace[last]:
                assert t > last+1
                changes.append(trace[last]+who)
            last = t
        assert r["recapture"] == (",".join(changes) or "-")
        results[order].update(changes)
        results[order].update(runs=1, histories=int(bool(changes)), multiple=int(len(changes)>1))
    fields = "runs histories multiple AR RA AS SA RS SR".split()
    print("order",*fields,sep="\t")
    for order,c in results.items():
        assert c["runs"] == 48
        print(order,*(c[k] for k in fields),sep="\t")
    assert all(sum(c[key] for c in results.values()) > 0 for key in fields)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    check()
