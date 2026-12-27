"""Verify the 0.2.0 compatibility evidence using only the committed records."""
from collections import Counter, defaultdict
import csv
from hashlib import sha256
from pathlib import Path
import re

here = Path(__file__).resolve().parent
candidate = "eccdb633ed0b7a7b124c8da425595e59d02984ee"
peer = "64827a11f86a2fa13a4e40499dbbb7d33f4d6f41"


def table(name):
    with (here/name).open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


def transcript(job):
    log = (here/f"{job}.log.txt").read_text()
    assert f"GROOVE {candidate} NERDSS {peer}" in log
    assert log.rstrip().endswith("exit=0") and "Traceback" not in log
    return log


def verify():
    for line in (here/"logs.sha256").read_text().splitlines():
        digest,name = line.split("  ",1)
        assert sha256((here/name).read_bytes()).hexdigest()==digest, name
    jobs = {r["job"]:r for r in table("queue.tsv")}
    receipts = table("receipts.tsv")
    assert len(receipts)==len(jobs)==2
    assert set(jobs)=={r["job"] for r in receipts}=={"376267","376269"}
    for r in receipts:
        job = jobs[r["job"]]
        assert job["variables"].startswith("REVISION="+candidate+",")
        assert (r["state"],r["exit"],r["queue"])==("F","0",job["queue"])
    log = transcript(376267)
    labels = ("inputs outputs imports exchange lipid_exchange rank_tables groups gathered workers "
              "chemistry spherical creation facilitated").split()
    runs = table("376267.candidate.tsv")
    assert [r["check"] for r in runs]==labels
    for r in runs:
        assert r["exit"]=="0" and float(r["seconds"])>0
        assert log.count("END "+r["check"]+" exit 0\n")==1
    assert "PASS 13 release checks" in log
    expected = {engine+"_"+key for engine in ["cpp","rust"] for key in
                ("ambiguous","missing","short","fraction")} | {"bad_side_tip"}
    rejects = re.findall(r"^PASS (\S+) exit ([1-9]\d*)$",log,re.M)
    assert len(rejects)==9 and set(rejects)=={(name,"1") for name in expected}
    models = defaultdict(list)
    for r in table("376267.imports.tsv"):
        assert r["result"]=="ok" and r["step"].isdigit()
        models[r["model"]].append(r["path"])
    assert "compartment" in models and len(models)==11
    assert all(sorted(v)==["dat","direct","model"] for v in models.values())
    exports = table("376267.exchange.tsv")
    assert len(exports)==len({r["path"] for r in exports})==17
    assert all(r["result"]=="pass" for r in exports)
    for marker in ("MATCH all 14 files on four runners","MATCH README native example",
                   "MATCH serial and two-rank native split","MATCH matrix Rust JSON split",
                   "PASS serial and distributed frames including empty snapshots",
                   "MATCH Rust gathered import and two-rank continuation restart.rsdat",
                   "PASS rust six conserved site totals and three pair columns",
                   "PASS cpp births 36234","PASS rust births 36234","MATCH full vs native cut"):
        assert marker in log,marker
    for fmt in ("json","dat"):
        for state in ("on","off"):
            assert f"PASS export checkpoint schedule {fmt} {state} " in log
    free = re.findall(r"^EQUILIBRIUM (cpp|rust) (\S+) rows 100 .* fraction ([0-9.]+)",log,re.M)
    assert len(free)==4 and {(a,b) for a,b,_ in free}=={
        (a,b) for a in ("cpp","rust") for b in ("A(ser~P)","B(thr~P)")}
    assert all(abs(float(v)-0.25)<=0.06 for _,_,v in free)
    catalysts = re.findall(r"^EQUILIBRIUM (\S+) frames .* Y fraction ([0-9.]+)",log,re.M)
    assert len(catalysts)==3 and {tag for tag,_ in catalysts}=={"rust_rates","cpp_rates","displaced"}
    assert all(abs(float(v)-1/6)<=0.04 for _,v in catalysts)
    numeric = transcript(376269)
    grids = re.findall(r"table (\d+) \[(\d+), (\d+)\] max errors \[(\S+), (\S+)\]",numeric)
    assert [int(i) for i,*_ in grids]==list(range(9))
    assert sum(int(a)+int(b) for _,a,b,*_ in grids)==2712
    assert max(float(v) for *_,a,b in grids for v in (a,b))<1e-6
    limits = re.findall(r"lipid (\d+) branch=(\d).*? raw_err=(\S+) p_err=(\S+) upper_err=(\S+) lower_err=(\S+)",numeric)
    assert [int(i) for i,*_ in limits]==list(range(14))
    assert Counter(branch for _,branch,*_ in limits)=={"0":2,"1":11,"2":1}
    assert [i for i,_,raw,*_ in limits if float(raw)>1e-8]==["6"]
    assert max(float(v) for _,_,_,*values in limits for v in values)<1e-8
    assert (here/"376269.release_precision.txt").read_bytes()==(
        here.parent/"9adn/376237.release_precision.txt").read_bytes()
    print("13 groups, 9 expected rejections, 33 imports, 17 exchanges, 4 deterministic runners")
    print("2712 table samples, 14 annular controls and the preserved upstream difference on key 6")


if __name__=="__main__":
    verify()
