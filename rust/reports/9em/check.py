"""Verify native surface stages, C++ self-reloads and matching suffixes."""
from csv import DictReader, reader
from hashlib import sha256
from itertools import product
from math import dist, isclose
from pathlib import Path
import sys

here = Path(__file__).resolve().parent
solver = "502eece93a3ba27ffa9b1c431b8fa22416b48f48"
original = "e4aa48b50dd68391d58147f3e2052dac2f16102b"
table = here/"exchange.tsv"
h = "8426ddf9f856e25e2ec3064e3515bd8a76c14b233169a03aef837696c14011c7"


def load():
    assert sha256(table.read_bytes()).hexdigest()==h
    with table.open() as f:
        rows = list(DictReader(f,delimiter="\t"))
    keys = [(b,c,n,s) for b,(c,n),s in product(("box","sphere"),(("held",1),("free",8),("tips",1)),(123,17,1,832))]
    assert [(r["boundary"],r["case"],int(r["copies"]),int(r["seed"])) for r in rows]==keys
    for row in rows:
        assert row["imports"]=="9"
        assert row["immediate"]==row["later"]==row["merged"]==row["current"]=="ok"
        assert row["old"]==row["old_back"]==("rng-4" if row["boundary"]=="sphere" else "-")
        assert all(len(bytes.fromhex(row[name+"_sha"]))==32 for name in ("direct","late","full"))
    return rows


def mt(path,i):
    state = (path/f"RESTARTS/rng_state{i}").read_bytes()[:4996]
    assert len(state)==4996
    return state


def outputs(path):
    with (path/"copy_numbers_time.dat").open() as f:
        labels,*rows = reader(f)
    stream = iter((path/"trajectory.xyz").read_bytes().splitlines())
    frames = {}
    for line in stream:
        step = int(next(stream).split()[1])
        xyz = [next(stream) for _ in range(int(line))]
        if step in frames:
            assert frames[step]==xyz
        frames[step] = xyz
    return labels,[r[1:] for r in rows],frames


def suffix(control,other,step,returned=False):
    target = other/"DATA" if returned else other
    header,counts,frames = outputs(control)
    h,c,f = outputs(target)
    assert header==h
    if returned:
        assert c[-2]==c[-1]
        c.pop()
    assert c==counts[step-11:]
    assert f=={i:frames[i] for i in range(step+int(returned),11)}
    assert (control/"final_coords.xyz").read_bytes()==(target/"final_coords.xyz").read_bytes()
    for i in range(step+1,11):
        assert mt(control,i)==mt(other,i)


def capture(failure,success):
    case = "sphere-held-1-17"
    assert "invalid carrier component" in (failure/case/"full_in.log").read_text()
    assert (failure/"job.log").read_text().endswith("exit=1\n")
    for path,digest in [("restart3.dat","ea9099a5520b91959524047e6ed19fafad6ed8315287831356a1cac73965577d"),
                        ("rng_state3","39ce77bd099a83e567e9958643a226dfe7faf4f9c52e2bb961119b09f39eb026")]:
        for job in (failure,success):
            file = job/case/"fresh/RESTARTS"/path
            assert sha256(file.read_bytes()).hexdigest()==digest
    text = (success/case/"fresh/RESTARTS/restart3.dat").read_text()
    a = list(map(float,text.split("#All Molecules")[1].splitlines()[4].split()))
    b = list(map(float,text.split("#All Complexes")[1].splitlines()[5].split()))
    assert isclose(dist(a,[0]*3),70,abs_tol=1e-10)
    r = dist(b,[0]*3)
    assert isclose(r,68.99990268918884,abs_tol=1e-10)
    assert dist(a,[x*70/r for x in b])<1e-10


def verify(root,rows):
    def job(n,rev=solver,tests=None):
        d = root/f"{n}.bcm11"
        log = (d/"job.log").read_text().splitlines()
        assert log[0]=="Testing "+rev
        if n!=317563:
            assert log[-1]=="exit=0"
        if tests:
            assert sum(int(x.split()[3]) for x in log if x.startswith("test result: ok."))==tests
        return d
    for n,count in [(317564,658),(317565,569),(317568,659),(317569,570)]:
        job(n,original if n<317567 else solver,count)
    run = job(317567)
    capture(job(317563,original),run)
    assert table.read_bytes()==(run/"surface_exchange.tsv").read_bytes()
    for name in ["sequence","fresh"]:
        name = "surface_"+name+".tsv"
        assert (job(317570)/name).read_bytes()==(job(317560,"e73b2c8a39a42f13ac9d9543c216cdfea15bd9da")/name).read_bytes()
    for row in rows:
        d = run/"-".join(list(row.values())[:4])
        for name in ("direct","late","full"):
            assert sha256((d/name/"restart.rsdat").read_bytes()).hexdigest()==row[name+"_sha"]
        for label,at in [("p1",3),("p2",3),("p3",3),("wait",3),("more",5),("late",7),("cut",7),("reuse",3)]:
            text = (d/label/"restart.dat").read_text()
            fingerprint,clock = text.split(" SA1 ")[1].splitlines()[0].split()
            lines = (d/label/"restart.rsdat").read_text().splitlines()
            assert lines[0].split()[1]=="11" and fingerprint==lines[1].split()[0]
            assert int(clock)==int(lines[3+int(lines[1].split()[2])])==at
        for name,target,step in [("from_parent","direct",3),("serial1","direct",3),
                                 ("serial2","direct",3),("serial3","direct",3),
                                 ("late_in","late",7),("resume","late",8),
                                 ("reuse_in","reuse",3),("reuse_next","reuse",6),("full_in","full",3)]:
            suffix(d/target,d/name,step)
        for name,target,step in [("immediate","direct",3),("later","late",8),("merged","full",3),("self","full",3)]:
            suffix(d/target,d/name,step,True)
        if row["boundary"]=="sphere":
            for previous in ("old","old_back"):
                assert mt(d/previous,4)!=mt(d/"full",4)
                assert (d/previous/"rng_state").read_bytes()[:4996]!=mt(d/"full",10)
            for i in range(4,11):
                assert mt(d/"old",i)==mt(d/"old_back",i)
    print("Verified the original rejection, 192 SA1 markers, all continuations and both inputs to the historical reader")


if __name__=="__main__":
    rows = load()
    print("216 imports, 72 C++ returns, 24 corrected self-reloads and 12 paired legacy differences")
    if len(sys.argv)>1:
        verify(Path(sys.argv[1]),rows)
