"""Check all differing snapshots and the exact replacement hashes."""
from collections import Counter, defaultdict
from hashlib import sha256
from pathlib import Path
from zipfile import ZipFile
import csv
import math

ROOT = Path(__file__).resolve().parent
NEXT = ROOT.parent/"9rl"


def records(folder):
    with (folder/"ordering.tsv").open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


def check(archive,seen,key,kind,left,right,phase):
    if kind=="same":
        assert left==right
        return
    assert left!=right
    a,b=[],[]
    for name,dest,expected in (("direct",a,left),("read",b,right)):
        path = key+"/"+phase+"/"+name+".rsdat"
        assert path not in seen
        seen.add(path)
        data = archive.read(path)
        assert sha256(data).hexdigest()==expected
        dest.extend(data.splitlines())
    assert len(a)==len(b) and a[0].split()[:2]==b[0].split()[:2]
    changes = [(x,y) for x,y in zip(a[1:],b[1:]) if x!=y]
    if kind=="order":
        assert len(changes)==2 and all(set(pair)=={b"2 0 3 0",b"4 0 5 0"} for pair in changes)
    else:
        assert kind=="other" and key.startswith("sphere-between-3-mixed-")
        (before,after), = changes
        x,y = before.split(),after.split()
        assert x[0]==b"3" and x[:4]+x[5:]==y[:4]+y[5:]
        old,new = float(x[4]),float(y[4])
        assert old-new == math.ulp(old)
        assert old == (-0.000010694227132956868 if phase=="cut" else -2.5314436042623027)


original,corrected = records(ROOT),records(NEXT)
assert len(original)==len(corrected)==320
stats = defaultdict(Counter)
checked = set()
with ZipFile(ROOT/"differences.zip") as z, ZipFile(NEXT/"differences.zip") as other:
    assert not other.namelist()
    for a,b in zip(original,corrected):
        assert all(a[k]==b[k] for k in ("case","variant","end","step","bonds","direct_sha256","final_sha256"))
        assert a["marker"]=="0" and int(b["marker"])==int(a["cut"]=="order")
        assert b["cut"]==b["tail"]=="same"
        assert b["direct_sha256"]==b["restored_sha256"] and b["final_sha256"]==b["resumed_sha256"]
        key = "{case}-{variant}-{end}/{step}".format(**a)
        check(z,checked,key,a["cut"],a["direct_sha256"],a["restored_sha256"],"cut")
        check(z,checked,key,a["tail"],a["final_sha256"],a["resumed_sha256"],"tail")
        stats[a["variant"],a["end"]].update(rows=1,order=int(a["cut"]=="order"),
            coordinate=int(a["cut"]=="other"),tail=int(a["tail"]!="same"),restored=1)
    assert set(z.namelist())==checked and len(checked)==56
keys = ("rows","order","coordinate","tail","restored")
print("variant","end",*keys,sep="\t")
for label,c in sorted(stats.items()):
    print(*label,*(c[k] for k in keys),sep="\t")
