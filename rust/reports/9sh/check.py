"""Check flat parent returns and the only eight changed serial headers."""
import csv
from hashlib import sha256
from pathlib import Path
import sys
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED

HERE = Path(__file__).resolve().parent
OLD = HERE.parent/"9jo"


def rows(folder,name):
    with (folder/name).open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


def compare(native, old, new):
    fields = native.decode().splitlines()
    assert fields[0].startswith("NERDSS-RS 13 ")
    _,step,n,_,count,m,_,_ = map(int,fields[1].split())
    assert (step,n,count)==(3,26,26)
    # These parent decks have the A and R sites followed by 12 C and 12 D.
    # Read the two endpoint IDs, independently of template serialization.
    products = []
    for line in fields[29:29+m]:
        i,si,j,sj = map(int,line.split())
        a,b = sorted((i,j))
        assert si==sj==0
        assert (a,b)==(0,1) or (2<=a<14<=b<26)
        products.append(int(a>=2))
    assert len(products)==m
    marker = b""
    if products!=sorted(products):
        marker = (" PB1 "+" ".join(map(str,[m,*products]))).encode()
    assert old.count(b"rMaxLimit = ")==1 and b" PB1 " not in old
    pos = old.index(b"\n",old.index(b"rMaxLimit = "))
    assert old[:pos]+marker+old[pos:] == new
    return marker.decode().strip()


def main(target=None):
    for name in ("requests.tsv","rows.tsv"):
        assert (HERE/name).read_bytes()==(OLD/name).read_bytes()
    assert len(rows(HERE,"plane_replay.tsv"))==32
    before,after = (rows(folder,"parents.tsv") for folder in (OLD,HERE))
    assert len(before)==len(after)==32
    changed = 0
    if target:
        root = target.parent
        assert (HERE/"plane_replay.tsv").read_bytes()==(root/"351076.bcm11/plane_replay.tsv").read_bytes()
    with ZipFile((target or HERE)/"splits.zip","x" if target else "r") as z:
        expected = set()
        for a,b in zip(before,after):
            case = a["case"]
            assert a==dict(b,restart=a["restart"])
            assert b["return"]==("0" if case.startswith("matched-") else "75")
            assert b["missing"]=="-" or b["return"]=="75"
            old,new,native = names = [case+"/"+f for f in ("old.dat","new.dat","new.rsdat")]
            expected.update(names)
            if target:
                folder = root/"354143.bcm11"/case
                files = [root/"336383.bcm11"/case/"back/restart.dat",folder/"back/restart.dat",folder/"split/restart.rsdat"]
                assert files[1].read_bytes()==(folder/"split/restart.dat").read_bytes()
                for name,source in zip(names,files):
                    z.writestr(ZipInfo(name),source.read_bytes(),compress_type=ZIP_DEFLATED)
                data = [f.read_bytes() for f in files]
            else:
                data = [z.read(name) for name in names]
            for content,row in zip(data,(a,b)):
                assert sha256(content).hexdigest()==row["restart"]
            marker = compare(data[2],data[0],data[1])
            if marker:
                print(case,marker)
                changed += 1
        assert len(z.namelist())==len(expected)==96 and set(z.namelist())==expected
    assert changed==8
    # rows.tsv has no header, unlike the request trace (#432).
    grid = {}
    with (HERE/"rows.tsv").open() as f:
        for rate,i,radius,value in csv.reader(f,delimiter="\t"):
            key = (float(rate),int(i))
            assert key not in grid
            grid[key] = (float(radius),float(value))
    for rate in (247.0475,2500000):
        assert all((rate,i) in grid for i in range(352))
    assert len(grid)==708 and sum(k==250000 for k,_ in grid)==4
    assert all(r==grid[2500000,i][0] for (_,i),(r,_) in grid.items())
    calls = rows(HERE,"requests.tsv")
    assert len(calls)==2036
    for request in calls:
        key = (float(request["k"]),int(request["index"]))
        if request["value"]=="missing":
            assert key not in grid
        else:
            assert grid[key]==(float(request["radius"]),float(request["value"]))
    print(f"Checked {len(after)} flat returns, {changed} native-derived markers, "
          f"{len(grid)} rows and {len(calls)} requests")


if __name__=="__main__":
    assert __debug__ and len(sys.argv) in (1,2)
    main(Path(sys.argv[1]) if len(sys.argv)==2 else None)
