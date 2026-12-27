"""Unchanged embedded NERDSS model and native continuation for #614."""
import csv
from runner import CPP, RUST, invoke, identical
from lipid_models import args, matrix, mode

files=matrix()
def counts(path):
    with (path/"copy_numbers_time.dat").open() as src:
        table=list(csv.reader(src))
    print(path.parent.name,table[0],table[1],table[-1])
    return table[0],[[float(x) for x in r] for r in table[1:]]

peer=invoke("peer",CPP,*args[:4],inputs=files)/"DATA"
full=invoke("rust",RUST,*mode,*args[:4],inputs=files)/"DATA"
expected=counts(peer)
actual=counts(full)
assert len(expected[0])==21 and len(expected[1])==2
assert actual==expected
cut=invoke("cut",RUST,*mode,*args[:4],"--until",4,inputs=files)/"DATA"
back=invoke("back",RUST,*mode,"-f","parms.inp","-r",cut/"restart.rsdat",inputs=files)/"DATA"
identical([path/"restart.rsdat" for path in [full,back]],"matrix split")
print("All 20 species columns and both frames agree. Native split agrees byte for byte.")
