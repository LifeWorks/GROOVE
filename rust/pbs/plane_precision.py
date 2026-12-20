"""Compare absolute binary64 ap2 output rows at the two affected v16 splits."""
import sys
from pathlib import Path
from array import array

source=Path(sys.argv[1])

def read(t,file):
    a=array("d")
    a.frombytes((source/str(t)/file).read_bytes())
    return a
with open("difference.tsv","w") as diff, open("precision.tsv","w") as out:
    print("split step row axis cpp rust delta",file=diff)
    print("split step axes_changed largest_nm axis",file=out)
    size=1200*3*3
    for t in [10,50]:
        a,b=read(t,"ap2.bin"),read(t,"rs.bin")
        if len(a)==(101-t)*size:
            assert a[-size:]==a[-2*size:-size]
            del a[-size:]
        assert len(a)==(100-t)*size and len(b)==len(a)+size,(len(a),len(b))
        for i in range(100-t):
            x,y=a[i*size:(i+1)*size],b[(i+1)*size:(i+2)*size]
            d=[abs(u-v) for u,v in zip(x,y)]
            print(t,t+i+1,sum(v!=0 for v in d),max(d),d.index(max(d)),file=out)
            for j,(u,v) in enumerate(zip(x,y)):
                if u!=v and f"{u:.6f}"!=f"{v:.6f}":
                    print(t,t+i+1,40000+j//3,j%3,repr(u),repr(v),repr(u-v),file=diff)
