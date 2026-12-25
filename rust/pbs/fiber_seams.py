"""Retain the last common state and compare original and resumed full-precision geometry."""
from collections import defaultdict
import csv
from hashlib import sha256
import math
from pathlib import Path
import shutil
import subprocess
import sys
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED

fixture = Path("rust/reports/dbaf1815b0f3")
files = ("A.mol","R.mol","coords","model.inp")
radius = 2*(1-1e-10)


def table(file):
    with file.open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


def positions(path):
    rows = path.read_text().split("#All Molecules and coordinates")[1].split("#All Complexes")[0].splitlines()
    count = int(rows[1].split()[0])
    data = {}
    for i,row in enumerate(rows[2:],2):
        fields = row.split()
        if len(fields) != 6 or fields[1:4] != ["0"]*3 or fields[5] != "0" or float(fields[0]) != .0001:
            continue
        particle, _, _, kind, _ = map(int,rows[i-1].split())
        location = tuple(map(float,rows[i+1].split()))
        partner = list(map(int,rows[i+4].split()))
        assert partner[0] == len(partner)-1 == 1-int(rows[i+2].split()[0])
        data[particle] = (kind,location,partner[1] if partner[0] else None)
    assert sorted(data) == list(range(count))
    return data


def records(directory, kinds):
    streams = defaultdict(dict)
    for line in (directory/"centers").read_text().splitlines():
        source,t,i,x,y,z,partner = line.split()
        streams[source,int(t)][int(i)] = (kinds[int(i)],tuple(map(float,(x,y,z))),
                                           None if partner == "-" else int(partner))
    return streams


def pairs(points, axial):
    free = {}
    links = set()
    for i,(kind,pos,mate) in points.items():
        assert len(pos) == 3 and all(math.isfinite(v) for v in pos)
        assert kind != axial or pos[1:] == (0.,0.)
        if mate is not None:
            assert points[mate][0] != kind and points[mate][2] == i
            if not kind:
                links.add((i,mate))
        elif not kind:
            for j,(other,q,partner) in points.items():
                if other and partner is None:
                    free[i,j] = math.dist(pos,q)
    return links, free


def digest(path):
    raw = path.read_bytes()[:4996]
    assert len(raw) == 4996
    return sha256(raw).hexdigest()


def xyz(path, n):
    lines = path.read_text().splitlines()
    width = 2+2*n
    return {int(lines[i+1].split()[-1]):[tuple(map(float,line.split()[1:])) for line in lines[i+2:i+width]]
            for i in range(0,len(lines),width)}


def keys(values):
    return ",".join(f"{a}-{b}" for a,b in sorted(values)) or "-"


def run(row, geo, summary, geometry, witnesses, archive):
    label, model, seed = [row[k] for k in ("case","model","seed")]
    name = "-".join((label,model,seed))
    d, old = root/name, original/name
    end, diff = int(row["steps"]), int(geo["first_diff"])
    cut = diff-1 if diff else 0
    d.mkdir()
    for file in files:
        shutil.copyfile(old/file,d/file)
    prior = old/"RESTARTS"
    if cut:
        for source,target in ((f"restart{cut}.dat","cpp.dat"),(f"rng_state{cut}","cpp.rng")):
            shutil.copyfile(prior/source,d/target)
    print(name,cut)
    with (d/"run.log").open("w") as log:
        subprocess.run([program,seed,str(cut)],cwd=d,stdout=log,stderr=log,timeout=120,check=True)
    initial = positions(prior/"restart1.dat")
    kinds = [initial[i][0] for i in range(len(initial))]
    data = records(d,kinds)
    ax = int(label[0] == "R")
    ref, current = [xyz(f/"trajectory.xyz",len(kinds)) for f in (old/"DATA",d/"rs")]
    assert set(ref) == set(current) == set(range(end+1))
    imported = ("import",cut) in data
    first = [0,0,0]
    first_at = lambda i,flag,t: t if flag and not first[i] else first[i]
    stats = defaultdict(int)
    prev = {}
    for t in range(1,end+1):
        cpp = positions(prior/f"restart{t}.dat")
        assert [cpp[i][0] for i in range(len(kinds))] == kinds
        states = {"cpp":cpp,"direct":data["direct",t]}
        if imported and t >= cut:
            states["import"] = data["import",t]
        tracks = {}
        for source,points in states.items():
            assert sorted(points) == list(range(len(kinds)))
            bonds, free = pairs(points,ax)
            rng = prior if source == "cpp" else d/("rs" if source == "direct" else "import")/"RESTARTS"
            code = digest(rng/f"rng_state{t}") if source != "import" or t > cut else digest(d/"cpp.rng")
            minimum = min(free.values(),default=math.inf)
            bad = {k for k,v in free.items() if v < radius}
            deep = {k for k,v in free.items() if v < 2-2e-9}
            stats[source] += bool(bad)
            stats[source+"_deep"] += bool(deep)
            tracks[source] = (bonds,code)
            pairs_text = ",".join(f"{a}-{b}={free[a,b]:.17g}" for a,b in sorted(free)) or "-"
            geometry.writerow([name,t,source,keys(bonds),keys(prev.get(source,set())-bonds),
                               len(free),pairs_text,minimum,keys(bad),keys(deep),code])
            prev[source] = bonds
        for i,flag in enumerate((ref[t]!=current[t], len(tracks["cpp"][0])!=len(tracks["direct"][0]),
                                 tracks["cpp"][1]!=tracks["direct"][1])):
            first[i] = first_at(i,flag,t)
        if cut and cut <= t <= diff+1:
            details = ["-"]*3
            if imported:
                delta = max(math.dist(states["direct"][i][1],states["import"][i][1]) for i in range(len(kinds)))
                details = [int(tracks["direct"][k] == tracks["import"][k]) for k in (0,1)]+[delta]
            witnesses.writerow([name,t,cut,keys(tracks["cpp"][0]),keys(tracks["direct"][0]),
                                int(tracks["cpp"][1] == tracks["direct"][1]),*details])
    if cut:
        for file in (*files,"cpp.dat","cpp.rng","before.rsdat"):
            archive.writestr(ZipInfo(name+"/"+file),(d/file).read_bytes(),compress_type=ZIP_DEFLATED)
        for t in (diff,diff+1):
            for filename in (f"restart{t}.dat",f"rng_state{t}"):
                archive.writestr(ZipInfo(name+"/"+filename),(prior/filename).read_bytes(),compress_type=ZIP_DEFLATED)
    assert stats["cpp"] == int(geo["overlap_steps"])
    reason = (d/"reason").read_text() if (d/"reason").is_file() else "-"
    summary.writerow([name,end,cut,*first,int(first == [int(row[k]) for k in ("xyz","count","rng")]),
                      int(imported) if cut else "-",reason,*[stats[s] for s in (
                          "cpp","cpp_deep","direct","direct_deep","import","import_deep")]])


if __name__ == "__main__":
    root, original = map(Path,sys.argv[1:])
    program = root/"cargo/debug/examples/fiber_seams"
    if not __debug__:
        raise SystemExit("enable assertions")
    runs, geometry = (table(fixture/(k+".tsv")) for k in ("mixed","geometry"))
    assert len(runs) == len(geometry) == 120
    with (root/"first.tsv").open("w") as summary, (root/"free.tsv").open("w") as detail, \
         (root/"seams.tsv").open("w") as cuts, ZipFile(root/"cuts.zip","x") as archive:
        a,b,c = [csv.writer(f,delimiter="\t",lineterminator="\n") for f in (summary,detail,cuts)]
        a.writerow(("case steps cut xyz count rng original imported reason cpp cpp_deep "
                    "direct direct_deep import import_deep").split())
        b.writerow("case step source bonds lost pairs distances min conflicts deep rng".split())
        c.writerow("case step cut cpp direct rng imported_bonds imported_rng delta".split())
        for row,geo in zip(runs,geometry):
            assert all(row[k] == geo[k] for k in ("case","model","seed"))
            run(row,geo,a,b,c,archive)
            for f in summary,detail,cuts:
                f.flush()
