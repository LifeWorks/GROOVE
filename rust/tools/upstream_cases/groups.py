"""Audit distributed bonded frames against owner files, trajectories and serial snapshots."""
import csv
import json
from collections import Counter
from runner import SRC, TEST, MPI, CPP_MPI, RUST, invoke, identical

mode = ["--nerdss-1.4"]
points = TEST/"point_types"
split = ["--distributed","2x1x1"]
ranks = [*split,"--rank-output"]
pinput = (points/"mixed.inp").read_text()
args = [*mode, "-f", "case.inp", "-m", points]
coords = ["-s","123","-c",points/"mixed.txt"]


def system(label, exe, *parameters, text=pinput):
    return invoke(label, exe, *parameters, inputs={"case.inp": text}) / "DATA"


def snapshots(d):
    return {int(f.stem): f for f in (d/"COMPLEXES").glob("*.json") if "_" not in f.name}


def read_frames(d, expected):
    paths = snapshots(d)
    assert sorted(paths) == expected, (d, sorted(paths), expected)
    both = False
    count = 0
    for t, f in sorted(paths.items()):
        data = json.loads(f.read_text())
        parts = [json.loads((f.parent/f"{r}_{t}.json").read_text()) for r in range(2)]
        norm = lambda rows: Counter(json.dumps(v, sort_keys=True) for v in rows)
        assert norm(data) == norm(parts[0])+norm(parts[1]), (t, data, parts)
        both |= all(parts)
        count += len(data)
        print("MATCH", d.parent.name, "step",t,"global",len(data),"owners",list(map(len,parts)))
    return count, both


def points_from_trajectories(d, expected):
    for t in expected:
        rows = {}
        for r in range(2):
            with (d/f"particles-{r}.tsv").open() as stream:
                for p in csv.DictReader(stream,delimiter="\t"):
                    if int(p["step"]) == t:
                        i = int(p["id"])
                        assert i not in rows
                        rows[i] = p
        assert len(rows) == 8
        pairs = []
        for i, p in sorted(rows.items()):
            if p["partner"] == "-":
                continue
            j = int(p["partner"])
            assert rows[j]["partner"] == str(i)
            if j > i:
                pairs.append((p,rows[j]))
        data = json.loads(snapshots(d)[t].read_text())
        assert len(data) == len(pairs)
        for obj, pair in zip(data, pairs):
            assert obj["names"] == ["AB"[int(p["kind"])] for p in pair]
            assert obj["coords"] == [[20 + float(p[k]) for k in "xyz"] for p in pair]
            assert obj["rotations"] == [[1,0,0,0]]*2
            edge, = obj["bonds"]
            assert sorted((edge["molindex1"],edge["molindex2"])) == [0,1]
            assert edge["site1"] == edge["site2"] == "x"
            spec, = obj["bond_types"].values()
            assert spec["sigma"] == (1.5 if int(pair[0]["state"]) else 1.)
        print("PASS independent partners, stable ordering and whole-box coordinates",t)


expected = [4,8,12,16,20,24]
a = system("domains", MPI, *args, *ranks, *coords)
count, both = read_frames(a, expected)
assert count and both
points_from_trajectories(a, expected)
b = system("restart", MPI, *args, *ranks, "-r", a/"restart-8/manifest")
read_frames(b, expected[2:])
for t in expected[2:]:
    identical([snapshots(d)[t] for d in (a,b)], f"point restart {t}")

# Start from a serial frame with bonds. Write before independent rank streams diverge.
serial = system("serial", RUST, *args, *coords, "--until","4")
frozen = system("from_serial", MPI,*args,*split,"--import-native",serial/"restart.rsdat",
                "-s","123","--until","4")
assert read_frames(frozen,[4])[0] > 0
identical([snapshots(d)[4] for d in (serial,frozen)],"serial point snapshot")
old = system("legacy",MPI,*args[1:],*split,*coords,"--until","4")
assert not snapshots(old) and len(list((old/"COMPLEXES").glob("*_4.json"))) == 2

# A populated nontrivial assembly with three different edges in a closed ring.
raw = (TEST/"bound_volume/third-false.inp").read_text().replace(
    "start parameters","start parameters\n    bondedComplexWrite = 2")
assembly = [*mode,"-f","case.inp","-m", SRC/"sample_inputs/VALIDATE_SUITE/homoTrimer"]
source = ["--import-cpp",TEST/"serial_assembly/false-22-5.txt","-s","1"]
ring = system("serial_ring",RUST,*assembly,*source,"--until","5",text=raw)
first = system("from_ring",MPI,*assembly,*ranks,*source,"--until","5",text=raw)
assert read_frames(first,[5])[0] == 1
assert len(json.loads(snapshots(first)[5].read_text())[0]["bonds"]) == 3
identical([snapshots(d)[5] for d in (ring,first)],"serial rigid snapshot")
advance = system("advance",MPI,*assembly,*ranks,*source,text=raw)
resume = system("continue_ring",MPI,*assembly,*ranks,"-r",advance/"restart-6/manifest",text=raw)
assert read_frames(advance,[6,8,10])[0] == 3
read_frames(resume,[8,10])
for t in [8,10]:
    identical([snapshots(d)[t] for d in (advance,resume)], f"assembly restart {t}")

# Direct upstream schedule and empty-array semantics on two distant particles.
empty = (TEST/"pair/short.inp").read_text().replace(
    "start parameters","start parameters\n    bondedComplexWrite = 4")
for name,exe,flags in [("peer",CPP_MPI,[]),("empty",MPI,[*mode,*split])]:
    d = invoke(name,exe,*flags,"-s","123","-m",TEST/"pair","-f","case.inp","-c","centers.csv",
               inputs={"case.inp":empty,"centers.csv":"A,-100,0,0\nR,100,0,0\n"})/"DATA"
    assert sorted(snapshots(d)) == [4,8,10]
    assert all(json.loads(f.read_text()) == [] for f in snapshots(d).values())
    if exe == MPI:
        assert read_frames(d,[4,8,10])[0] == 0
print("PASS serial and distributed frames including empty snapshots")
