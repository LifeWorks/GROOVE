"""Reconcile changed encounter totals against old and current partition ownership."""
from collections import Counter
import csv
import sys

from rank_history import ROOT, REPORT, OLD, NEW, compare, read, table

COMPARE = {"history","later","remote","new_peer"}
EXTRA = {"9ic_planar_b","9ic_planar_ab"}


def supplement():
    review = ROOT.parent/"351524.bcm11"
    log = (review/"job.log").read_text().splitlines()
    assert log[0]=="Review 63ae49a060c45fbdf4a660fae020424970101803 9qa partial"
    assert log[-1]=="exit=0"
    base = REPORT.parent
    old = {r["test"]:r for r in read(base/"9pa/comparison.tsv") if r["file"]=="catalytic.tsv"}
    jobs = {r["test"]:r for r in read(base/"9qa/queue.tsv")}
    results = {r["test"]:r for r in read(base/"9qa/receipts.tsv")}
    for r in read(review/"comparison.tsv"):
        test = r["test"]
        if r["file"]!="catalytic.tsv" or test not in EXTRA:
            continue
        assert r["match"]=="0" and r["dropped"]=="-"
        assert r["job"]==jobs[test]["job"]==results[test]["job"]
        assert results[test]["state"]=="F" and results[test]["exit"]=="0"
        assert old[test]["match"]=="1" and old[test]["observed"]==r["expected"]
        yield dict(test=test,file=r["file"],previous=old[test]["job"],current=r["job"],
                   rows=128,old_sha256=r["expected"],new_sha256=r["observed"])


def scope(r):
    if r["test"].startswith("9ic_"):
        return "planar"
    return {"coupled.tsv":"population","birth.tsv":"population",
            "removal_rates.tsv":"population","catalytic.tsv":"rates",
            "partners.tsv":"rates","additions.tsv":"additions"}.get(r["file"])


class Totals:
    def __init__(self, rows):
        self.rows = rows
        self.data = [Counter(), Counter()]

    def step(self, header, owner, before, after):
        tag, *fields = header.split()
        ext = list(map(int,fields[4:]))
        first = None
        if tag=="NRDM6":
            assert ext[1]>0 and len(ext)>=ext[1]+2
            first = ext[2]
        for counts,h in zip(self.data,(before,after)):
            for a,b in h:
                counts["history"] += 1
                if first is not None and b>=first:
                    counts["new_peer"] += 1
                if b>=9:
                    counts["later"] += 1
                    counts["remote"] += int(owner[a]!=owner[b])

    def check(self):
        for row,counts in zip(self.rows,self.data):
            for k in COMPARE & row.keys():
                assert int(row[k])==counts[k],(row,k,counts[k])


def complete(base,files,row,histories,remote):
    assert sum(map(len,histories.values()))==int(row["history"])
    if "shards" in row:
        assert int(row["shards"])==len(histories)*int(row["ranks"])


def main():
    assert __debug__ and sys.argv[2]==NEW
    subset = sys.argv[3]
    expected = {"population":5,"rates":4,"planar":3,"additions":6}
    chosen = [r for r in read(REPORT/"tables.tsv") if subset==scope(r)]
    if subset=="planar":
        chosen.extend(supplement())
    assert len(chosen)==expected[subset]==len({r["test"] for r in chosen})
    with (ROOT/"frames.tsv").open("x") as f, (ROOT/"removed.tsv").open("x") as g, \
         (ROOT/"segments.tsv").open("x") as h,(ROOT/"inputs.tsv").open("x") as z:
        frames,removed,segments,inputs = [csv.writer(stream,delimiter="\t",lineterminator="\n")
                                         for stream in (f,g,h,z)]
        frames.writerow("test row step format ranks live previous current removed changed_ranks".split())
        removed.writerow("test row step owner point other_rank peer partner distance weight state source".split())
        keys = "history later remote new_peer".split()
        segments.writerow(["test","row","variant","seed","case","first","last",
                           *(k+suffix for k in keys for suffix in ("_old","_new"))])
        inputs.writerow("test file previous current old_sha256 new_sha256 changed removed".split())
        for info in chosen:
            test = info["test"]
            left,a = table(info,"previous",OLD,"old_sha256")
            right,b = table(info,"current",NEW,"new_sha256")
            changed = total = 0
            for i,(x,y) in enumerate(zip(a,b),1):
                if x==y:
                    continue
                assert x.keys()==y.keys() and all(x[k]==y[k] for k in x.keys()-COMPARE)
                assert int(x["history"])>int(y["history"])
                stats = Totals((x,y))
                total += compare(test,i,[left,right],[x,y],frames,removed,complete,stats.step)
                stats.check()
                segments.writerow([test,i,*(x[k] for k in ("variant","seed","case","first","last")),
                                   *(r.get(k,"-") for k in keys for r in (x,y))])
                changed += 1
                if changed%32==0:
                    print(test,changed,"rows checked")
            assert changed>0
            if test not in EXTRA:
                assert changed==int(info["changed"])
            inputs.writerow([*(info[k] for k in ("test","file","previous","current",
                                                  "old_sha256","new_sha256")),changed,total])
            print(test,changed,"changed rows",total,"removed")
            for stream in (f,g,h,z):
                stream.flush()


if __name__=="__main__":
    main()
