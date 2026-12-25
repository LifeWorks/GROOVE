"""Verify the new point writer and the independent population convention."""
import csv
from hashlib import sha256
from pathlib import Path
import re

HERE = Path(__file__).resolve().parent
REPORTS = HERE.parent
SHA = "31d8bb8200e509cb2358fa64d3ee66d922b4bdc9"


def table(name):
    with (HERE/name).open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


def repeated(name, stage):
    assert (HERE/name).read_bytes()==(REPORTS/stage/name).read_bytes()
    return table(name)


def check_counts(jobs):
    for test,number in [("space",69),("serial",928),("functional",807)]:
        log = (HERE/(jobs[test]+".log.txt")).read_text()
        assert sum(map(int,re.findall(r"test result: ok\. (\d+) passed",log)))==number
    old = {row["test"]:row for row in table("../9qa/tables.tsv")}
    for i,name in enumerate(("population","death","birth"),1):
        claim = old["domain_coupled_pop"+str(i)]
        assert claim["file"]==name+".tsv"
        assert sha256((HERE/claim["file"]).read_bytes()).hexdigest()==claim["sha256"]
        assert len(table(claim["file"]))==[210,231,198][i-1]
    print("Verified 69 spatial, 928 serial and 807 release tests and 639 population records")


def mixed():
    steps = observations = 0
    for shape in ("box","sphere"):
        rows = repeated(shape+".tsv","9sm")
        assert len(rows)==96
        labels = {(r["stage"],r["case"],r["mode"]):r for r in rows}
        assert len(labels)==96
        cases = {row["case"] for row in rows}
        assert len(cases)==8 and all(k.startswith(shape+"-") for k in cases)
        for row in rows:
            assert int(row["frames"])==1+int(row["end"])-int(row["start"])
            steps += int(row["frames"])
            observations += int(row["reports"])
            case,mode = row["case"],row["mode"]
            peer = labels["9rq",case,mode]
            for key in ("start","end","ranks","threads","balanced","frames","switches","joins","releases",
                        "cross","migrated","reports","pose","counts","transitions"):
                assert row[key]==peer[key],(case,mode,key)
            if mode in ("text","balanced"):
                direct = labels[row["stage"],case,{"text":"native","balanced":"fresh"}[mode]]
                assert all(row[k]==direct[k] for k in ("pose","counts","labels","transitions"))
        assert sum(int(r["joins"]) for r in rows)>0
        assert sum(int(r["releases"]) for r in rows)>0
    print("Checked 192 mixed segments,",steps,"frames,",observations,"observations including repeated layouts")


def competing():
    both,partial = (repeated(name+".tsv","9sl") for name in ("AR","R"))
    assert len(both)==len(partial)==20
    for a,b in zip(both,partial):
        assert a["selection"]=="AR" and b["selection"]=="R"
        assert a==dict(b,selection="AR",transitions=a["transitions"])
    selected = [r for r in both if r["layout"]=="four"]
    assert sorted(int(r["seed"]) for r in selected)==[1,17,123,832]
    totals = [sum(int(r[name]) for r in selected) for name in
              ("joins","releases","same","mixed","simultaneous","both","cross","migrations")]
    assert totals==[85,75,102,58,50,23,44,89]
    print("Verified 40 competing segments with 160 distinct four-rank events")


if __name__=="__main__":
    assert __debug__
    records = table("receipts.tsv")
    assert len(records)==10
    assert all(r["state"]=="F" and r["exit"]=="0" for r in records)
    jobs = {r["test"]:r["job"] for r in records}
    assert len(jobs)==10
    for row in table("queue.tsv"):
        assert jobs[row["test"]]==row["job"]
        assert row["variables"].split(",")[0]=="REVISION="+SHA
    check_counts(jobs)
    mixed()
    competing()
