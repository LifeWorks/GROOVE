"""Read the original, both edited exports and the independent C++ returns."""
from hashlib import sha256
from decimal import Decimal
from io import StringIO
from pathlib import Path
import csv
import math
import sys

here=Path(__file__).resolve().parent
revision="cef77aa34aa4ab20982f94020d8bfd64d5db1add"
jobs={"transfer":318572,"pair":318574}


def sha(path):
    return sha256(path.read_bytes()).hexdigest()


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


def poses(path):
    raw = (path/"trajectory.xyz").read_text().splitlines()
    width = int(raw[0])
    assert width in (4,6,16)
    frames = {}
    for offset in range(0,len(raw),width+2):
        time = int(raw[offset+1].split()[-1])
        xyz = [line.split() for line in raw[offset+2:offset+width+2]]
        assert len(xyz)==width and frames.setdefault(time,xyz)==xyz
        for label,*coords in xyz[::width//2]:
            dist = math.hypot(*map(float,coords))
            if label in ("A","B"):
                assert dist>=24-2e-6 if label=="A" else dist<=24+2e-6
            else:
                assert label=="inr" and dist<=400+2e-6
    return frames


def sample(d,row):
    cut = int(row["cut"])
    for name in ("middle","edited","later"):
        lines = (d/name/"restart.dat").read_text().splitlines()
        geometry, = [s for s in lines if s.startswith("implicitLipidsParams =")]
        cutoff, = [s for s in lines if s.startswith("rMaxLimit =")]
        assert len(geometry.split(" TX1 ")[1].split())==9
        writer, source = map(int,cutoff.split(" BR1 ")[1].split())
        a,b,*_ = (d/name/"restart.rsdat").read_text().splitlines()
        layout = int(a.split()[1])
        assert writer == int(b.split()[0]) and (layout==46)==(writer!=source)
        assert layout == (17 if name=="later" else int(row[name]))
    for name in ("full","staged","resume"):
        assert sha(d/name/"restart.rsdat")==row["sha256"]
    full = d/"full"
    for name in ("middle_serial","edited_serial","foreign"):
        for filename in ("copy_numbers_time.dat","trajectory.xyz","observables_time.dat","final_coords.xyz"):
            assert sha(d/name/filename)==sha(full/filename)
    back = d/"back"
    exact = sha(full/"final_coords.xyz")==sha(back/"DATA/final_coords.xyz")
    assert int(exact)==int(row["back_xyz"])
    first, other = poses(full),poses(back/"DATA")
    assert list(first)==list(range(cut,11)) and list(other)==list(range(cut+1,11))
    delta=Decimal(0)
    differences=[]
    inward=outward=0
    for time in other:
        for i, ((name,*x),(peer,*y)) in enumerate(zip(first[time],other[time])):
            assert name==peer
            for axis,a,b in zip("xyz",x,y):
                if a!=b:
                    delta=max(delta,abs(Decimal(a)-Decimal(b)))
                    differences.append(f"{time}/{i}/{axis}/{a}/{b}")
        width=len(first[time])//2
        for before,after in zip(first[time-1][::width],first[time][::width]):
            inward+=before[0]=="A" and after[0]=="B"
            outward+=before[0]=="B" and after[0]=="A"
        assert (full/f"RESTARTS/rng_state{time}").read_bytes()[:4996]==(
            back/f"RESTARTS/rng_state{time}").read_bytes()[:4996]
    return [inward,outward,len(other),str(delta),",".join(differences) or "-",sha(full/"trajectory.xyz")]


def table(root):
    out=StringIO()
    w=csv.writer(out,delimiter="\t",lineterminator="\n")
    for kind,job in jobs.items():
        folder=root/f"{job}.bcm11"
        log=(folder/"job.log").read_text().splitlines()
        assert log[0]=="Testing "+revision and log[-1]=="exit="+str(int(kind=="pair"))
        if kind=="pair":
            assert log[-2]=="AssertionError: 1"
        for row in read(folder/"compartment_rates.tsv"):
            if not out.tell():
                w.writerow(["job","kind",*row,"inward","outward","frames","max_error_nm","differences","trajectory_sha256"])
            name="-".join(row[k] for k in ("shape","case","seed"))
            w.writerow([job,kind,*row.values(),*sample(folder/name,row)])
    return out.getvalue()


if __name__=="__main__":
    if not __debug__ or len(sys.argv)!=3:
        raise SystemExit("measure.py PBS_ROOT OUTPUT")
    (Path(sys.argv[2])/"rates.tsv").write_text(table(Path(sys.argv[1])))
