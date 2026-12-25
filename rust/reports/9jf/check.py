"""Audit every distance in the archived traces, then reproduce all 15 restart seams."""
from collections import Counter, defaultdict
import csv
import gzip
from itertools import product
import math
from pathlib import Path
import re
import subprocess
import sys
from zipfile import ZipFile

here = Path(__file__).resolve().parent
sys.path.insert(0,str(here.parents[1]/"pbs"))
from fiber_seams import positions, records, digest, pairs, table, radius, keys, files


def links(text):
    values = {tuple(map(int,p.split("-"))) for p in text.split(",")} if text != "-" else set()
    assert keys(values) == text
    return values


def distances(row):
    result = {}
    if row["distances"] != "-":
        for entry in row["distances"].split(","):
            key, value = entry.split("=")
            result[tuple(map(int,key.split("-")))] = float(value)
    assert int(row["pairs"]) == len(result)
    assert all(math.isfinite(x) and x >= 0 for x in result.values())
    assert float(row["min"]) == min(result.values(),default=math.inf)
    assert links(row["conflicts"]) == {k for k,v in result.items() if v < radius}
    assert links(row["deep"]) == {k for k,v in result.items() if v < 2-2e-9}
    return result


def examine(name, rows, totals):
    left,right = {"double":(2,2),"triple":(2,1),"mirror":(1,2),"chain":(2,2),"dense":(4,4)}[name.split("-")[1]]
    for origin,frames in rows.items():
        previous = set()
        ids = list(frames)
        assert ids == list(range(ids[0],ids[-1]+1))
        for t,frame in frames.items():
            bound = links(frame["bonds"])
            assert links(frame["lost"]) == previous-bound
            previous = bound
            free = distances(frame)
            assert re.fullmatch("[0-9a-f]{64}",frame["rng"])
            a,b = set(range(left)),set(range(left,left+right))
            for i,j in bound:
                a.remove(i)
                b.remove(j)
            assert set(free) == set(product(a,b))
            totals[origin].update(steps=1, bonds=len(bound), pairs=len(free), conflicts=int(frame["conflicts"]!="-"),
                                  deep=int(frame["deep"]!="-"))
    for t,frame in rows["direct"].items():
        assert frame["conflicts"] == "-"
        if t in rows["import"]:
            other = rows["import"][t]
            assert other["conflicts"] == "-"
            same = frame["bonds"] == other["bonds"] and frame["rng"] == other["rng"]
            totals["import"]["same"] += int(same)


def replay(root, archive, name, rows, cut, writer):
    d = root/name
    d.mkdir()
    for file in (*files,"cpp.dat","cpp.rng","before.rsdat",f"restart{cut+1}.dat",f"restart{cut+2}.dat",
                 f"rng_state{cut+1}",f"rng_state{cut+2}"):
        (d/file).write_bytes(archive.read(name+"/"+file))
    seed = name.split("-")[-1]
    with (d/"run.log").open("w") as log:
        subprocess.run([root/"cargo/debug/examples/fiber_seams",seed,str(cut),"restore"],cwd=d,
                       stdout=log,stderr=log,timeout=120,check=True)
    first = positions(d/"cpp.dat")
    kinds = [first[i][0] for i in range(len(first))]
    axial = int(name.startswith("R-"))
    data = records(d,kinds)
    assert len(data) == 64+65-cut
    for (origin,t),p in data.items():
        ref = rows[origin][t]
        bonds,free = pairs(p,axial)
        assert bonds == links(ref["bonds"]) and free == distances(ref)
        rng = d/("rs" if origin == "direct" else "import")/"RESTARTS"/f"rng_state{t}"
        assert digest(d/"cpp.rng" if origin == "import" and t == cut else rng) == ref["rng"]
    for t in range(cut,cut+3):
        state = positions(d/("cpp.dat" if t == cut else f"restart{t}.dat"))
        bonds,free = pairs(state,axial)
        assert bonds == links(rows["cpp"][t]["bonds"]) and free == distances(rows["cpp"][t])
        assert digest(d/("cpp.rng" if t == cut else f"rng_state{t}")) == rows["cpp"][t]["rng"]
        if t != cut+1:
            continue
        old = links(rows["cpp"][cut]["bonds"])
        direct = links(rows["direct"][t]["bonds"])
        assert links(rows["direct"][cut]["bonds"]) == old
        assert rows["cpp"][t]["rng"] == rows["direct"][t]["rng"]
        assert rows["cpp"][t]["deep"] != "-"
        for edge in sorted(links(rows["cpp"][t]["deep"])):
            i,j = edge if not axial else edge[::-1]
            separation = math.dist(first[i][1],first[j][1])
            frozen = [int(first[k][2] is not None) for k in (i,j)]
            writer.writerow([name,t,i,j,*frozen,separation,free[edge],keys(old-bonds),
                             keys(direct-bonds),keys(bonds-direct),int(separation < radius)])


def check(root):
    traces = defaultdict(lambda: defaultdict(dict))
    with gzip.open(here/"free.tsv.gz","rt") as f:
        for row in csv.DictReader(f,delimiter="\t"):
            group = traces[row["case"]][row["source"]]
            t = int(row["step"])
            assert t not in group
            group[t] = row
    totals = defaultdict(Counter)
    controls = table(here.parent/"dbaf1815b0f3/mixed.tsv")
    original = table(here/"first.tsv")
    assert len(original) == len(controls) == len(traces) == 120
    with ZipFile(here/"cuts.zip") as archive, (root/"branches.tsv").open("w") as f:
        assert len(archive.namelist()) == len(set(archive.namelist())) == 165
        writer = csv.writer(f,delimiter="\t",lineterminator="\n")
        writer.writerow(("case step fiber bulk fiber_bound bulk_bound before cpp released "
                         "restored new exposed").split())
        for r,c in zip(original,controls):
            name = r["case"]
            cut = int(r["cut"])
            assert name == "-".join(c[k] for k in ("case","model","seed"))
            assert r["original"] == "1" and all(r[k] == c[k] for k in ("steps","xyz","count","rng"))
            rows = traces[name]
            assert len(rows["cpp"]) == len(rows["direct"]) == int(c["steps"])
            assert (len(rows) == 3) == bool(cut)
            examine(name,rows,totals)
            if cut:
                assert r["imported"] == "1" and len(rows["import"]) == 65-cut
                replay(root,archive,name,rows,cut,writer)
    assert totals["cpp"]["steps"] == totals["direct"]["steps"] == 4160
    assert totals["import"]["steps"] == 918
    assert len(table(here/"seams.tsv")) == 45
    for r in table(here/"seams.tsv"):
        assert r["imported_bonds"] == r["imported_rng"] == "1"
        frames = traces[r["case"]]
        t = int(r["step"])
        assert all(r[k] == frames[k][t]["bonds"] for k in ("cpp","direct"))
        assert int(r["rng"]) == int(frames["cpp"][t]["rng"] == frames["direct"][t]["rng"])
    fields = "steps pairs bonds conflicts deep".split()
    with (root/"summary.tsv").open("w") as f:
        print("origin",*fields,"matching_direct_bonds_rng",sep="\t",file=f)
        for origin in ("cpp","direct","import"):
            counts = totals[origin]
            print(origin,*(counts[k] for k in fields),counts.get("same","-"),sep="\t",file=f)
    print((root/"summary.tsv").read_text(),end="")
    print("120 histories reviewed, 15 paired checkpoints replayed")


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 2:
        raise SystemExit("use check.py OUTPUT with assertions enabled")
    check(Path(sys.argv[1]))
