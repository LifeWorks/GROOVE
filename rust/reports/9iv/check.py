"""Verify the spatial add-file ledger and rerun the archived three-rank step-4 cuts."""
from collections import Counter
from hashlib import sha256
from pathlib import Path
import shutil
import sys

here = Path(__file__).resolve().parent
sys.path.insert(0,str(here.parents[1]/"pbs"))
replay = len(sys.argv) == 2
if not replay:
    sys.argv.append(".")
import domain_assembly_additions as test


def files(name):
    return test.table(here/(name+".tsv"))


def check():
    assert __debug__
    jobs, receipts = files("queue"), files("receipts")
    assert len(jobs) == len(receipts) == 10
    for job, receipt in zip(jobs,receipts):
        assert all(job[k] == receipt[k] for k in ("job","test","queue"))
        assert receipt["state"] == "F"
        assert receipt["exit"] == ("1" if job["job"] == "335818" else "0")
        log = (here/(job["job"]+".log.txt")).read_text()
        assert log.startswith("Testing "+job["variables"].split(",")[0].split("=")[1])
        assert log.rstrip().endswith("exit="+receipt["exit"])
    rows = files("rigid_additions")
    saved = files("rigid_components")
    assert len(rows) == 64 and len(saved) == 224
    assert Counter(r["case"] for r in rows) == dict.fromkeys(test.cases,16)
    assert Counter(r["case"] for r in saved) == dict.fromkeys(test.cases,56)
    print("case\tsegments\tcuts\tequivalent_pairs\tdirect_new_bonds\tlater_new_bonds\ttotal_at_step_10")
    for case in test.cases:
        old = {r["run"]:r for r in rows if r["case"] == case}
        pieces = {(r["run"],int(r["step"])):r for r in saved if r["case"] == case}
        assert len(old) == 16 and len(pieces) == 56
        seen = {}
        pairs = 0
        for label, shape, threads, start, end, _, prefix, ref in test.runs:
            r = old[label]
            count = sum(test.sizes[:3+max(0,min(2,prefix-1))])
            n = int(shape[0])*int(shape[2])*int(shape[4])
            assert [int(r[k]) for k in ("ranks","threads","start","end","prefix","population")] == [
                n,threads,start,end,prefix,count]
            assert r["reference"] == (ref or "-")
            if ref and label != "tail":
                pairs += 1
                assert all(r[k] == old[ref][k] for k in (
                    *test.fields,"new_bonds","associations","releases","max_bonds"))
            if start == end:
                assert all(int(r[k]) == 0 for k in ("associations","releases","new_bonds","regions"))
            for t in range(min(start+1,end),end+1):
                row = pieces[label,t]
                assert int(row["population"]) == count and int(row["ranks"]) == n
                w = int(row["writer"])
                assert seen.setdefault(prefix,w) == w
                if t > start:
                    assert row["writer"] == row["history"]
                if ref:
                    assert all(row[k] == pieces[ref,t][k] for k in (
                        "writer","history","bonds","retained","components"))
        assert len(set(seen.values())) == 5
        assert int(old["direct"]["new_bonds"]) > 0
        if not case.startswith("wide"):
            assert int(pieces["one",1]["retained"]) > 0
            for label in ("slow","first","both","ready"):
                assert int(pieces[label,1]["history"]) == seen[0]
                assert pieces[label,1]["retained"] == pieces["one",1]["retained"]
        result = test.inspect(case,here/case,4,3,4,seen,(0,0,0,1,4))
        assert tuple(map(str,result)) == tuple(pieces["again",4][k] for k in
                                               ("writer","history","retained","bonds","components"))
        if case == "box":
            trace = here/"335818"
            assert "ITR:5,BOND,A,0,0,D,7,1" in (trace/"events.dat.txt").read_text().splitlines()
            assert test.inspect(case,trace,5,1,4,seen,(0,0,0,1,1))[-1] == pieces["direct",5]["components"]
            assert "[0, 0, 0, 1, 1]" in (here/"335818.log.txt").read_text()
        print(case,len(old),len(pieces),pairs,old["direct"]["new_bonds"],
              old["final"]["new_bonds"],old["final"]["population"],sep="\t")
        if replay:
            folder = test.setup(case)
            for record in (here/case/"inputs.sha256").read_text().splitlines():
                key, path = record.split()
                assert sha256((folder/path).read_bytes()).hexdigest() == key
            shutil.copytree(here/case/"restart-4",folder/"again/restart-4")
            for tag,grid,threads in (("single","1x1x1",1),("hybrid","1x2x1",2),("many","2x2x1",1)):
                dest,n = test.run(folder,4,10,tag,grid,threads,"again",test.edits,hierarchical=grid != "1x1x1")
                got = test.validate(dest,n,4,10,"ABCDE")
                assert all(test.digest(got[k]) == old["final"][k] for k in test.fields)
                for t in range(5,11):
                    data = test.inspect(case,dest,t,n,4,seen,(0,0,0,1,4))
                    assert data[-1] == pieces["final",t]["components"]
    if replay:
        print("Verified twelve saved continuations and 72 component digests")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    check()
