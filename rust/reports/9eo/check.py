"""Check surface contact histories, returned serial suffixes and residual geometry."""
from csv import DictReader
from hashlib import sha256
from itertools import product
from math import dist, hypot
from pathlib import Path
import sys

from geometry import cases, measures, poses

here = Path(__file__).resolve().parent
sys.path.insert(0,str(here.parent/"9em"))
from check import mt, outputs

solver = "415cceb919fe5b3a0cbc5affa85fb8ac11e26ea0"
original = "130a13f4fb2e236333c5db7546190bc6f6913676"
trial = "72538f36ec79b20e4572778379bc1017f072e0fc"
groups = [317583,317584,317585,317586]
keys = ["fresh","original","reload","resumed","returned","reopened","back"]


def table(name,digest):
    f = here/(name+".tsv")
    assert sha256(f.read_bytes()).hexdigest()==digest
    with f.open() as source:
        return list(DictReader(source,delimiter="\t"))


def load():
    old = table("original","61efaf518956322f8a28b3707f801378e373364cef5ebadae0b3c711b0b8c587")
    rows = table("corrected","b46cb09fbd5fc03e4b3a5ddc9d8d5ce43b982bb8a8a8b732875ff51f8b5fca33")
    grid = product(("box","sphere"),("1.35","1.8"),("123","17","1","832","23","61","99","314"))
    for tab,exact in [(old,25),(rows,27)]:
        assert sum(all(r[k]=="ok" for k in keys) for r in tab)==exact
    assert [tuple(list(r.values())[:3]) for r in rows]==list(grid)
    assert sum(r["keep"]=="40" for r in rows)==22
    assert sum("111" in r["series"] for r in rows)==3
    failures = {}
    for before,r in zip(old,rows):
        case = "-".join(list(r.values())[:3])
        assert list(before.values())[:3]==list(r.values())[:3]
        assert r["stop"]=="10" and r["keep"] in ("10","40")
        assert r["after"]==r["series"] and len(r["series"].split(","))==9
        assert all(len(bytes.fromhex(r[k]))==32 for k in ("keep_sha","stop_sha"))
        if before["fresh"].startswith("rng"):
            failures[case]=before["fresh"]
        expected = dict.fromkeys(keys,"ok")
        if case in cases:
            step = cases[case][1]
            for k in (["fresh","original"] if case.endswith("-99") else ["returned","back"]):
                expected[k]=f"xyz-{step}"
        assert {k:r[k] for k in keys}==expected
    assert failures=={"sphere-1.35-832":"rng-8","sphere-1.35-23":"rng-2","sphere-1.8-832":"rng-9"}
    stats = table("geometry","ceda295135f693837292d745821976a4c96ae056d05fc9de5d7c9c2adbfdeafb")
    assert len(stats)==10
    for ref,now in zip(stats[::2],stats[1::2]):
        assert ref["case"]==now["case"] and (ref["arm"],now["arm"])==("cpp","rust")
        if ref["case"].endswith("-99"):
            assert float(now["max_component_delta"])<4e-10
            assert float(ref["center_ax"])<42.2887765<float(now["center_ax"])
            continue
        assert abs(float(now["tip_distance"])-1)<1e-12
        if ref["case"].startswith("box"):
            assert float(ref["tip_distance"])>1.0000005
            assert now["anchor_a"]==now["anchor_b"]==ref["anchor_a"]==ref["anchor_b"]
        else:
            assert all(abs(float(now[k])-70)<1e-12 for k in ("anchor_a","anchor_b"))
            assert 69.99285<float(ref["anchor_b"])<69.99287
    return rows,stats


def suffix(want,other,at,returned=False,tolerance=0):
    dest = other/"DATA" if returned else other
    h,counts,frames = outputs(want)
    labels,rows,poses_by_step = outputs(dest)
    if returned:
        assert rows[-2]==rows[-1]
        rows.pop()
    assert h==labels and rows==counts[at-11:]
    assert sorted(poses_by_step)==list(range(at+int(returned and at>0),11))
    for i in range(at+1,11):
        assert mt(want,i)==mt(other,i)
    def positions(a,b):
        if not tolerance:
            assert a==b
            return
        assert len(a)==len(b)==6
        for left,right in zip(a,b):
            x,y = left.split(),right.split()
            assert x[0]==y[0] and len(x)==len(y)==4
            assert max(abs(float(p)-float(q)) for p,q in zip(x[1:],y[1:]))<=tolerance+1e-12
    for i,xyz in poses_by_step.items():
        positions(frames[i],xyz)
    positions((want/"final_coords.xyz").read_bytes().splitlines()[2:],
              (dest/"final_coords.xyz").read_bytes().splitlines()[2:])


def verify(root,rows,stats):
    def job(n,rev=solver,code=0):
        d = root/f"{n}.bcm11"
        lines = (d/"job.log").read_text().splitlines()
        assert lines[0]=="Testing "+rev and lines[-1]==f"exit={code}"
        if n in (317593,317599):
            assert lines[-2]=="AssertionError: 27"
        return d
    archive = [job(n,original,int(n!=317584)) for n in groups]
    data = [line for j,d in enumerate(archive) for line in (d/"surface_contacts.tsv").read_bytes().splitlines(keepends=True)[int(j>0):]]
    assert b"".join(data)==(here/"original.tsv").read_bytes()
    prior = job(317593,trial,1)
    run = job(317599,solver,1)
    for d in [prior,run]:
        assert (d/"surface_contacts.tsv").read_bytes()==(here/"corrected.tsv").read_bytes()
    for name,digest in [("surface_exchange","8426ddf9f856e25e2ec3064e3515bd8a76c14b233169a03aef837696c14011c7"),
                        ("rigid_rates","d075eb287fec40b5cc0b71af2c05bc9c864311cdcdfbcbc32ccba12180adda02"),
                        ("surface_rates","aff1872810903182b64758c9cc974523cb11076f296529a4bb4930675d58ab53")]:
        n = 317602+["surface_exchange","rigid_rates","surface_rates"].index(name)
        assert sha256((job(n)/(name+".tsv")).read_bytes()).hexdigest()==digest
    assert list(measures(root,317599))[1:]==[[r["case"],int(r["step"]),r["arm"],*map(float,list(r.values())[3:])] for r in stats]
    failed = prior/"box-1.35-1/change_joined.log"
    assert "invalid assembly bond" in failed.read_text()
    fixture = here.parents[1]/"tests/fixtures/surface_add"
    raw = archive[0]/"box-1.35-1/change_cut_back"
    for src,dst in [("restart4.dat","planar4.bin"),("rng_state4","rng4.bin")]:
        assert (raw/"RESTARTS"/src).read_bytes()==(fixture/dst).read_bytes()
    _,ai,_,_,bi,_ = poses(raw,3)
    assert abs(hypot(1,ai[2]-bi[2])-float(stats[0]["tip_distance"]))<1e-12
    assert replay(rows,[run]*4,archive,legacy=True)==3


def replay(rows,runs,archive,legacy=False):
    """Check all 32 cases, allowing a separate PBS replay for each group."""
    joined = reruns = 0
    assert len(rows)==32 and len(runs)==len(archive)==4
    for i,row in enumerate(rows):
        case = "-".join(list(row.values())[:3])
        d,old = runs[i//8]/case,archive[i//8]/case
        def state(name):
            return (d/name/"restart.rsdat").read_bytes()
        def writer(name):
            return state(name).decode().splitlines()[1].split()[0]
        def fields(name):
            version = state(name).split()[1].decode()
            line = state(name).decode().splitlines()[1].split()
            return (line[1],line[2]) if version in ("41","42") else (version,line[1])
        def returned(label):
            nonlocal reruns
            back = label+"_back"
            src = d/back
            if src.exists():
                reruns += 1
            else:
                src = old/back
            for f in ("rng_state","restart.dat"):
                assert (src/f).read_bytes()==(d/label/f).read_bytes()
            return src
        assert state("split")==state("control")
        rounding = 1e-6 if legacy and case.endswith("-99") and case.startswith("sphere") else 0
        suffix(d/"control",old,0,True,rounding)
        suffix(d/"control",d/"import",2,False,rounding)
        suffix(d/"control",returned("parent"),2,True)
        for mode,col in [("change","keep"),("stop","stop")]:
            label = mode+"_cut"
            marker = (d/label/"restart.dat").read_text().split(" BR1 ")[1].splitlines()[0].split()
            assert state(label).split()[1].decode()==row[col]
            layout,step = fields(label)
            assert layout in ("10","40") and step=="2"
            assert marker==[writer(label),writer("parent" if layout=="40" else label)]
            assert state(mode+"_native")==state(mode+"_direct")
            assert sha256(state(mode+"_direct")).hexdigest()==row[col+"_sha"]
            want,src = d/(mode+"_direct"),returned(label)
            suffix(want,d/(mode+"_in"),2)
            error = 0
            if "111" in row["series"]:
                joined += 1
                at = cases[case][1]
                cleaned = d/(mode+"_saved")
                assert state(mode+"_joined")==state(mode+"_split")
                assert int(fields(mode+"_saved")[1])==at
                if case.startswith("box"):
                    _,ai,_,_,bi,_ = poses(want,at)
                    assert abs(dist(ai,bi)-1)<1e-12
                    error = 1e-6
                else:
                    error = 0.01
                suffix(want,d/(mode+"_joined"),at,False,error+1e-5)
            suffix(want,src,2,True,error)
    assert joined==6
    print("Verified 96 C++ returns, 32 independent starts, 96 cut imports, 6 post-join imports, 102 native continuations")
    return reruns


if __name__=="__main__":
    rows,stats = load()
    print("32 contact cases, 22 v40 cuts, 27 exact, 2 rounding cases, 3 geometric differences")
    if len(sys.argv)>1:
        verify(Path(sys.argv[1]),rows,stats)
