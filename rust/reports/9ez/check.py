"""Verify independent output conversions and every deterministic continuation."""
from collections import Counter
from csv import DictReader
from hashlib import sha256
from pathlib import Path
import sys

here = Path(__file__).resolve().parent
sys.path.insert(0,str(here.parents[1]/"pbs"))
from mpi_output import compare, coordinates
from surface_workers import cases, compare_frames, fingerprint

jobs = {
    "initial":(317841,"03b6f41425f4310b0da6e3329525f6407cbc64ca",2948),
    "frames":(317845,"2e00ad1c77f6e7e0848ee95e5b43f8bad6cb4e78",4047)
}
surface = "71a3423d2c5209123b0be45f2ef471a3076fba45"
tests = "e6151071f95727cf448925527ca2d6fbdfb3e7a5"


def rows(path):
    with path.open() as f:
        return list(DictReader(f,delimiter="\t"))


def check():
    files = (here/"tables.sha256").read_text().splitlines()
    assert len(files)==3
    for line in files:
        digest,name = line.split()
        assert sha256((here/name).read_bytes()).hexdigest()==digest
    for name,(_,_,files) in jobs.items():
        data = rows(here/(name+".tsv"))
        assert len(data)==95 and sum(int(r["files"]) for r in data)==files
        assert Counter(r["engine"] for r in data)=={"mpi":37,"serial":30,"hybrid":21,"rayon":7}
        assert Counter(r["layout"] for r in data)=={"43":54,"22":39,"8":2}
        assert sum(r["reference"]!="-" for r in data)==65
        for shape,seed in cases:
            case = f"{shape}-{seed}"
            group = {r["label"]:r for r in data if r["case"]==case}
            expected = "direct rayon0 mpi1 mpi2 mpi4 hybrid2 prefix cut tail migrated threaded marked returned".split()
            if case=="box-17":
                expected.extend("legacy legacy4 cpp cpp4".split())
            assert list(group)==expected
            assert {r["ranks"] for r in group.values() if r["engine"]=="mpi"}=={"1","2","4"}
            assert group["cut"]["ranks"]=="2" and group["migrated"]["ranks"]=="4"
            assert group["threaded"]["threads"]=="4" and group["returned"]["threads"]=="2"
            for label,r in group.items():
                assert r["layout"]==("8" if label.startswith("legacy") else "43" if shape=="box" else "22")
                for k in ("native","rng"):
                    assert len(bytes.fromhex(r[k]))==32
                    if r["reference"]!="-":
                        assert r[k]==group[r["reference"]][k]
                    if label=="tail":
                        assert r[k]==group["direct"][k]
    contacts = rows(here/"contacts.tsv")
    assert contacts==rows(here.parent/"9es/planar.tsv")+rows(here.parent/"9es/contacts.tsv")[16:]
    assert len(contacts)==32
    assert all(all(r[k]=="ok" for k in ("fresh","original","reload","resumed","reopened")) for r in contacts)
    assert all(r["returned"]==r["back"] for r in contacts)
    assert [(r["boundary"],r["dx"],r["seed"],r["returned"]) for r in contacts if r["returned"]!="ok"]==[
        ("box","1.35","1","xyz-4"),("sphere","1.8","832","xyz-9"),("sphere","1.8","23","xyz-3")]
    print("190 segments with 130 worker comparisons and 14 native tails")
    print("32 contact replays, all counts and MT records match, 29 exact XYZ returns")


def verify(root):
    for name,(number,rev,_) in jobs.items():
        base = root/f"{number}.bcm11"
        log = (base/"job.log").read_text().splitlines()
        assert log[0]=="Testing "+rev and log[-1]=="exit=0"
        assert (base/"workers.tsv").read_bytes()==(here/(name+".tsv")).read_bytes()
        data = rows(base/"workers.tsv")
        for r in data:
            folder = base/r["case"]
            path = folder/r["label"]
            files = fingerprint(path)
            assert len(files)==int(r["files"])
            assert files["restart.rsdat"]==r["native"] and files["rng_state"]==r["rng"]
            if r["reference"]!="-":
                other = folder/r["reference"]
                if r["label"]=="mpi4":
                    compare(path,other,4)
                    compare_frames(other,folder/"merged",name=="frames")
                    for frame in (folder/"merged").glob("0_*.cif"):
                        size,ids,records = coordinates(frame)
                        parts = [coordinates(path/"PDB"/f"{j}_{frame.stem.split('_')[1]}.cif") for j in range(4)]
                        assert all(p[0]==size for p in parts)
                        assert ids==set.union(*(p[1] for p in parts))
                        assert records==[row for p in parts for row in p[2]]
                else:
                    assert files==fingerprint(other)
    runs = []
    for n,limit in [(317789,16),(317824,8),(317825,8)]:
        d = root/f"{n}.bcm11"
        log = (d/"job.log").read_text().splitlines()
        assert log[0]=="Testing "+surface
        if n!=317789:
            assert log[-1]=="exit="+str(int(n==317825))
        selected = rows(d/"surface_contacts.tsv")[:limit]
        assert len(selected)==limit
        for r in selected:
            folder = d/"-".join(list(r.values())[:3])
            for mode,key in [("change","keep"),("stop","stop")]:
                for suffix in ("native","direct"):
                    p = folder/(mode+"_"+suffix)/"restart.rsdat"
                    assert sha256(p.read_bytes()).hexdigest()==r[key+"_sha"]
        runs.extend(selected)
    assert runs==rows(here/"contacts.tsv")
    for n,score in [(317846,684),(317847,593)]:
        log = (root/f"{n}.bcm11/job.log").read_text().splitlines()
        assert log[0]=="Testing "+tests and log[-1]=="exit=0"
        assert sum(int(l.split()[3]) for l in log if l.startswith("test result: ok"))==score
    print("Verified all 6995 files, merged CIF coordinates and contact restart pairs")


if __name__=="__main__":
    check()
    if len(sys.argv)>1:
        verify(Path(sys.argv[1]))
