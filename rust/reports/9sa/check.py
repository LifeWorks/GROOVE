"""Reconcile all three return paths against the mixed import report."""
from collections import Counter, defaultdict
from itertools import product
from pathlib import Path
import csv
import math

ROOT = Path(__file__).resolve().parent


def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


source = {(r["case"],r["step"]):r for r in rows(ROOT.parent/"9ry/exchange.tsv")}
old = rows(ROOT.parent/"9rx/exchange.tsv")
assert len(source)==len(old)==640
for r in old:
    new = source[r["case"],r["step"]]
    assert new["own"]=="1"
    assert r["read"]=="0" and r["reason"].endswith("require PS1 counters")
    assert new["read"]=="1" or new["reason"].endswith(("overlapping free pair", "require PS1 counters"))
writers=("cpp","rust","rewritten")
expected = {(case,t,w) for (case,t),w in product(source,writers) if int(t)<10}
results = defaultdict(Counter)
fields = ("state","pose","labels","associations","rng")
for r in rows(ROOT/"return.tsv"):
    case,t,w = r["case"],r["step"],r["writer"]
    expected.remove((case,t,w))
    assert (r["exit"]=="refused") == (w=="rewritten" and source[case,t]["read"]=="0")
    assert r["reader"] == ("cpp" if case.startswith("box-") else "sphere-cpp")
    sums = results[w]
    if r["exit"]=="refused":
        assert w=="rewritten" and source[case,t]["read"]=="0" and r["frames"]=="0"
        sums.update(refused=1)
        continue
    n = 10-int(t)
    assert int(r["frames"])==n and r["exit"]=="0"
    assert r["pb1"] in ("0","1") and math.isfinite(float(r["peak_error"]))
    if w=="rewritten":
        assert source[case,t]["read"]=="1"
        assert all(int(r["baseline_"+k])==n for k in fields)
        assert 0 <= float(r["baseline_error"])<=1e-10
    if w!="rust":
        assert r["bound"]==source[case,t]["bound"]
    assert all(0<=int(r[k])<=n for k in fields)
    sums.update(cuts=1,frames=n,pb1=int(r["pb1"]),occupied=int(int(r["bound"])>0))
    sums.update({k:int(r[k]) for k in fields})
assert not expected
assert [results[w]["cuts"] for w in writers]==[576,576,352]
assert results["rewritten"]["refused"]==224 and results["rust"]["pb1"]==0
assert results["rewritten"]["frames"]==1740
summary=("cuts","refused","frames","pb1","occupied",*fields)
print("writer",*summary,sep="\t")
for writer in writers:
    print(writer,*(results[writer][k] for k in summary),sep="\t")
