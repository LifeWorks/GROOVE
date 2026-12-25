"""Reconcile resident label changes in archived serial and MPI traces."""
import csv
from itertools import product
from pathlib import Path

root = Path(__file__).resolve().parent
modes = dict(residents=("OI",), inside=("OZ",), outside=("YI",),
             first_y=("YI", "OZ"), first_z=("OZ", "YI"), joint=("YI", "OZ"))
slots = "IBCODA"


def table(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def counts(mode, changes):
    totals = [0]*6
    for t, i, first, last in changes:
        assert 1 <= t <= 10 and 0 <= i < 6 and slots[i] in (first, last)
        pair = first+last
        if pair not in ("AB", "BA", "CD", "DC"):
            assert pair in modes[mode] or pair[::-1] in modes[mode]
            assert i in (0, 3) and (1 < t <= 3 or 6 < t)
            totals[2*(t > 6)+(i == 3)] += 1
        else:
            totals[4+(t > 6)] += 1
    return totals


def serial():
    folder = root.parent/"9uk"
    keys = list(product(("cross", "close"), modes, ("1", "2", "7", "17", "123", "832")))
    fields = [p+"_"+s for p,s in product(("n","s"), ("parent","half","added","three","pause","six","open"))]
    fields.extend(("cpp_1", "cpp_3", "cpp_6"))
    saved, trace = table(folder/"returns.tsv"), table(folder/"history.tsv")
    assert len(saved) == len(keys) and len(trace) == 11*len(keys)
    for k, key in enumerate(keys):
        row = saved[k]
        assert tuple(row[f] for f in ("setup","mode","seed")) == key
        assert all(row[f] == "ok" for f in fields)
        assert int(row["bonds"]) == 2*(key[0] == "close")
        before = slots
        moves = []
        for t, frame in enumerate(trace[11*k:11*k+11]):
            assert tuple(frame[f] for f in ("setup","mode","seed")) == key and int(frame["step"]) == t
            after = frame["kinds"]
            assert len(after) == 6
            moves.extend((t,i,a,b) for i,(a,b) in enumerate(zip(before,after)) if a != b)
            before = after
        yield ("serial", *key, *counts(key[1], moves))


def distributed(folder=root, extra=False):
    parts = ("one","four","half","both","begin","split","stop","quiet","held_many","open",
             "direct","advanced","tail")
    samples = [(name,mode) for name,mode in product(("cross","close","seam"), modes)]
    if extra:
        samples = [(f"cross-{s}",m) for s,m in product((1,2,7,17,832), ("residents","inside","joint"))]
    keys = [(n,m,p) for (n,m),p in product(samples, parts)]
    segments = table(folder/"segments.tsv")
    index = {(r["case"],r["mode"],r["part"]): r for r in segments}
    assert len(index) == len(segments) and list(index) == keys
    transfers = {key: [] for key in index}
    for r in table(folder/"transfers.tsv"):
        key = r["case"], r["mode"], r["part"]
        t = int(r["step"])
        assert int(index[key]["start"]) < t <= int(index[key]["end"])
        transfers[key].append((t, int(r["id"]), r["before"], r["after"]))
    for key, record in index.items():
        assert len(transfers[key]) == int(record["changes_wall"])
        assert len({x[:2] for x in transfers[key]}) == len(transfers[key])
    for name, mode in samples:
        legs = []
        for a,b in (("one","four"),("begin","split"),("quiet","held_many"),("direct","advanced")):
            x, y = (name,mode,a), (name,mode,b)
            assert transfers[x] == transfers[y]
            for f in list(segments[0])[-9:]:
                assert index[x][f] == index[y][f]
            legs.extend(transfers[x])
        assert transfers[name,mode,"tail"] == [x for x in legs if x[0] > 8]
        state = list(slots)
        for _, i, a, b in legs:
            assert state[i] == a
            state[i] = b
        scene, _, seed = name.partition("-")
        yield ("mpi", scene, mode, seed or "-", *counts(mode, legs))


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    print("engine\tsetup\tmode\tseed\tI_2_3\tO_2_3\tI_7_10\tO_7_10\told_1_6\told_7_10")
    for row in (*serial(), *distributed()):
        print(*row, sep="\t")
