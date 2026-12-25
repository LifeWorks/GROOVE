"""Retain individually verified replacements without changing old comparison results."""
import csv
from hashlib import sha256
from io import StringIO
import json
from pathlib import Path
import sys

REPORTS = Path(__file__).resolve().parents[1]/"reports"


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def key(row):
    return row["test"], row["file"]


def compared(data, skip):
    if skip == "-":
        return sha256(data).hexdigest()
    head, *rows = csv.reader(StringIO(data.decode()), delimiter="\t")
    omit = skip.split()
    assert len(head)==len(set(head)) and set(omit)<set(head)
    assert all(len(row)==len(head) for row in rows)
    keep = [i for i,k in enumerate(head) if k not in omit]
    return sha256("".join("\t".join(row[i] for i in keep)+"\n" for row in [head,*rows]).encode()).hexdigest()


def audited():
    tables = {key(r):r for r in read(REPORTS/"9rp/tables.tsv")}
    fixed = {r["test"]:r for r in read(REPORTS/"9ru/summary.tsv") if r["test"]!="all"}
    result = {}
    for r in tables.values():
        if r["test"] in fixed:
            assert fixed[r["test"]]["segments"]==r["changed"]
            result[key(r)] = r["current"],r["old_sha256"],r["new_sha256"],r["new_sha256"],"9ru"
    assert len(result)==len(fixed)==11
    for part in ("additions","planar","rates","population"):
        for r in read(REPORTS/"9rv"/part/"inputs.tsv"):
            assert key(r) not in result
            result[key(r)] = r["current"],r["old_sha256"],r["new_sha256"],r["new_sha256"],"9rv"
    assert len(result)==29 and tables.keys() <= result.keys()
    calls = read(REPORTS/"9rd/sources.tsv")
    previous = {key(r):r for r in read(REPORTS/"9pa/comparison.tsv")}
    for k in {key(r) for r in calls}:
        old, = (r for r in calls if key(r)==k and r["job"]==previous[k]["job"])
        new, = (r for r in calls if key(r)==k and r!=old)
        assert old["compared_sha256"]==previous[k]["observed"]
        result[k] = new["job"],old["compared_sha256"],new["compared_sha256"],new["raw_sha256"],"9rd"
    assert len(result)==34
    return result


def verify(current, production, out):
    approved = audited()
    results = [r for r in read(current/"comparison.tsv") if r["match"]=="0"]
    assert len(results)==34 and {key(r) for r in results}==approved.keys()
    files = {key(r):r for r in read(current/"tables.tsv")}
    jobs = {r["test"]:r for r in read(REPORTS/"9qa/receipts.tsv")}
    print("test","file","job","review","previous","expected","raw","dropped","source",sep="\t")
    for r in sorted(results,key=key):
        test,name = k = key(r)
        job,old,new,raw,stage = approved[k]
        assert job==r["job"]==files[k]["job"]==jobs[test]["job"]
        assert jobs[test]["exit"]=="0" and raw==files[k]["sha256"]
        assert old==r["expected"] and new==r["observed"] and old!=new
        stored = {"9if_reactions":"reactive","9is_fixed_workers_retry":"rigid",
                  "9iu_correlated":"balance"}.get(test)
        relative = Path("9qa",stored,name) if stored else Path("9sb","checked",test,name)
        if production:
            data = (production/(job+".bcm11")/name).read_bytes()
            if stored:
                assert data==(current/stored/name).read_bytes()
        else:
            data = (REPORTS/relative).read_bytes()
        assert sha256(data).hexdigest()==raw and compared(data,r["dropped"])==new
        if out and not stored:
            dest = out/relative.relative_to("9sb")
            dest.parent.mkdir(parents=True,exist_ok=True)
            with dest.open("xb") as f:
                f.write(data)
        print(test,name,job,stage,old,new,raw,r["dropped"],relative,sep="\t")


if __name__=="__main__":
    if len(sys.argv)==3:
        out = Path(sys.argv[1])
        prod = out.parent
        assert json.loads((REPORTS/"9qa/config.json").read_text())["revision"]==sys.argv[2]
        verify(prod/"352492.bcm11",prod,out)
    else:
        assert len(sys.argv)==1
        verify(REPORTS/"9qa",None,None)
