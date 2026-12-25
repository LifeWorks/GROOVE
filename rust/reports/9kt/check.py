"""Replay native and serial cuts immediately surrounding all competing-track divergences."""
import csv
import math
from pathlib import Path
import subprocess
import sys
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parents[1]/"pbs"))
from fiber_seams import digest, keys, positions, radius, records, table
from fiber_crowd import end, read_counts, read_xyz, geometry


def links(value):
    data = {tuple(map(int, item.split("-"))) for item in value.split(",")} if value != "-" else set()
    assert keys(data) == value
    return data


def contact(points, i, j):
    return math.dist(points[i][1], points[j][1])


def gap(a, b):
    return max(math.dist(a[i][1], b[i][1]) for i in a)


def contents(file, raw, bundle, capturing):
    if capturing:
        data = raw.read_bytes()
        bundle.writestr(ZipInfo(file), data, compress_type=ZIP_DEFLATED)
        return data
    return bundle.read(file)


def check_cut(branch, shift, histories, root, origin, bundle, cuts, events, positions_out):
    name, first = branch["case"], int(branch["first"])
    order, _, _, seed, _ = name.split("-")
    names = "".join(c*2 for c in order)
    kinds = [order.index(c) for c in names]
    cut = first + shift
    d = root/f"{name}-{cut}"
    d.mkdir()
    tag = f"{name}/cut-{cut}"
    for f in ("model.inp", "coords", *(c+".mol" for c in order)):
        if shift == -1:
            data = contents(name+"/"+f, origin/name/f, bundle, capturing)
        else:
            data = bundle.read(name+"/"+f)
        (d/f).write_bytes(data)
    tracks = {}
    for line, atom in zip((d/"coords").read_text().splitlines(),names):
        v = line.split()
        assert v[3] == atom
        tracks[atom] = tuple(map(float,v[-2:]))
    for file, key in (("cpp.dat",f"restart{cut}.dat"), ("cpp.rng",f"rng_state{cut}")):
        raw = contents(tag+"/"+file, origin/name/"RESTARTS"/key, bundle, capturing)
        (d/file).write_bytes(raw)
    parent = positions(d/"cpp.dat")
    expected = histories[name,"cpp",cut]
    assert digest(d/"cpp.rng") == expected["rng"]
    args = [root/"cargo/debug/examples/fiber_seams",seed,str(cut)]
    if not capturing:
        (d/"before.rsdat").write_bytes(bundle.read(tag+"/before.rsdat"))
        args.append("restore")
    print(name, first, cut, flush=True)
    with (d/"test.log").open("w") as log:
        subprocess.run(args,cwd=d,stdout=log,stderr=log,check=True,timeout=90)
    if capturing:
        contents(tag+"/before.rsdat", d/"before.rsdat", bundle, True)
    data = records(d,kinds)
    counts = read_counts(d/"rs",0)
    frames = read_xyz(d/"rs",0,names)
    errors = []
    for t in range(1,end+1):
        ref = histories[name,"direct",t]
        bound, diag = geometry(data["direct",t],names,tracks,counts[t],frames[t])
        assert keys(bound) == ref["bonds"] and diag[2] == "-"
        assert digest(d/f"rs/RESTARTS/rng_state{t}") == ref["rng"]
    if shift == 0:
        at = data["direct",first]
        before = positions(root/f"{name}-{first-1}/cpp.dat")
        assert keys(links(branch["prior"])) == histories[name,"cpp",first-1]["bonds"]
        assert keys(links(branch["reference"])) == histories[name,"direct",first]["bonds"]
        assert keys(links(branch["source"])) == expected["bonds"]
        assert branch["conflicts"] == expected["conflicts"]
        for i,j in sorted(links(expected["conflicts"])):
            free = contact(parent,i,j)
            prior = contact(before,i,j)
            rust = contact(at,i,j)
            pairs = {p for p in links(branch["prior"]) if i == p[0] or j == p[1]}
            assert pairs and pairs <= links(branch["released"])
            kept = pairs & links(branch["reference"])
            assert free < 2-2e-9 and parent[i][2] is None and parent[j][2] is None
            assert bool(kept) or rust >= radius
            events.writerow([name,first,i,j,keys(pairs),keys(kept),prior,free,rust,
                             int(prior < radius),int(branch["same_rng"])])
    imported = ("import",cut) in data
    reason = (d/"reason").read_text() if not imported else "-"
    assert imported == (expected["conflicts"] == "-")
    if not imported:
        assert reason == "overlapping free pair"
        cuts.writerow([name,shift,cut,1,0,reason,expected["conflicts"],*(["-"]*9)])
        return
    incoming = data["import",cut]
    assert all(incoming[i][2] == parent[i][2] for i in incoming)
    local_counts = read_counts(d/"import",cut)
    local_frames = read_xyz(d/"import",cut,names)
    differences = {}
    for t in range(cut,end+1):
        actual = data["import",t]
        bound, diag = geometry(actual,names,tracks,local_counts[t],local_frames[t])
        assert diag[2] == "-"
        code = digest(d/"cpp.rng" if t == cut else d/f"import/RESTARTS/rng_state{t}")
        direct = histories[name,"direct",t]
        error = gap(data["direct",t],actual)
        errors.append(error)
        for kind, unequal in (("counts",local_counts[t] != counts[t]),
                              ("xyz",local_frames[t] != frames[t]),
                              ("partners",keys(bound) != direct["bonds"]),
                              ("rng",code != direct["rng"]), ("centers",error > 2e-9)):
            if unequal:
                differences.setdefault(kind,t)
        positions_out.writerow([name,shift,cut,t,error,keys(bound),direct["bonds"],
                                int(code == direct["rng"]),int(local_counts[t] == counts[t]),
                                int(local_frames[t] == frames[t])])
    cuts.writerow([name,shift,cut,1,1,reason,expected["conflicts"],gap(parent,incoming),len(errors),
                  max(errors),sum(v>2e-9 for v in errors),
                  *(differences.get(k,"-") for k in ("counts","xyz","partners","rng","centers"))])


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    root = Path(sys.argv[1])
    capturing = len(sys.argv) == 3
    origin = Path(sys.argv[2]) if capturing else here
    bundle = root/"cuts.zip" if capturing else here/"cuts.zip"
    branches = [r for r in table(here.parent/"9kr/check/first.tsv") if r["mode"] == "fresh"]
    timeline = table(here.parent/"9kr/crowd_steps.tsv")
    histories = {(r["case"],r["origin"],int(r["step"])):r for r in timeline}
    assert len(branches) == 29 and len(histories) == len(timeline)
    with ZipFile(bundle,"x" if capturing else "r") as z, (root/"cuts.tsv").open("w") as f, \
         (root/"branches.tsv").open("w") as g, (root/"frames.tsv").open("w") as h:
        cuts,events,results = [csv.writer(fp,delimiter="\t",lineterminator="\n") for fp in (f,g,h)]
        cuts.writerow("case offset cut native imported reason conflicts incoming frames max_error "
                      "over_2e_minus9 counts xyz partners rng centers".split())
        events.writerow("case first bulk axial incident kept prior cpp rust inside_before equal_rng".split())
        results.writerow("case offset cut step error import_bonds direct_bonds rng counts xyz".split())
        for branch in branches:
            for shift in (-1,0,1):
                check_cut(branch,shift,histories,root,origin,z,cuts,events,results)
        expected = sum(11+len(r["case"].split("-")[0]) for r in branches)
        assert len(z.namelist()) == len(set(z.namelist())) == expected
