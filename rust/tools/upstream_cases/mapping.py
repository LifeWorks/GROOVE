"""Compare actual fields, preserving order, boolean types and integer identity."""
import json
import math
import os
from collections import Counter
from pathlib import Path
from runner import RUN, CONVERT, invoke

src = Path(os.environ["GROOVE_ARCHIVES"])
targets = RUN / "tmp"
cases = [r.split("\t")[0] for r in (src/"upstream/cases.tsv").read_text().splitlines()
         if r and not r.startswith("#")]


def compare(a,b,at,delta,diffs):
    if type(a) in (int,float) and type(b) in (int,float):
        if a != b and (type(a) is int or not math.isclose(a,b,rel_tol=0.,abs_tol=delta)):
            diffs[at]+=1
    elif type(a) is not type(b):
        diffs[at+" type"]+=1
    elif isinstance(a,dict):
        for key in a.keys()^b.keys():
            diffs[at+"."+key+" missing"]+=1
        for key in a.keys()&b.keys():
            compare(a[key],b[key],at+"."+key,delta,diffs)
    elif isinstance(a,list):
        if len(a)!=len(b):
            diffs[at+" count"]+=1
        for x,y in zip(a,b):
            compare(x,y,at+"[]",delta,diffs)
    elif a!=b:
        diffs[at]+=1


failed = False
for name in cases:
    ref = json.loads((src/"cases"/name/"DATA/restart.json").read_bytes())
    # A positional conversion lacks a stateChangeIface row. Compare
    # the recovered fields with the original JSON, including that pair.
    for path, delta in [(targets/f"{name}.json", 0.),(targets/f"{name}-dat.json",1e-19)]:
        diffs = Counter()
        compare(ref,json.loads(path.read_bytes()),"",delta,diffs)
        print("COMPARE",path.name,"absolute",delta,"differences",sum(diffs.values()),diffs.most_common(8))
        failed |= bool(diffs)
    peer = invoke(name, CONVERT, targets/f"{name}.json","normalized.json","peer.dat")
    diffs = Counter()
    compare(ref,json.loads((peer/"normalized.json").read_bytes()),"",0.,diffs)
    print("UPSTREAM_RELOAD", name, "differences",sum(diffs.values()),diffs.most_common(8))
    failed |= bool(diffs)
assert len(cases)==11 and not failed
print("PASS exact 1.4 JSON recovery, text recovery at original 1e-19 precision and upstream reload")
