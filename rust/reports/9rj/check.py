"""Verify the matching allocations and terminal reports for non-running jobs."""
from pathlib import Path
import csv

ROOT = Path(__file__).resolve().parent


def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


def report(folder,job,suffix):
    header,*lines = (folder/(job+suffix+".txt")).read_text().splitlines()
    assert header==f"Job Id: {job}.bcm11"
    result = dict(line.split(" = ",1) for line in lines)
    assert len(result)==len(lines)
    return result


print("stage","job","test","host","attempts","replacement","queue",sep="\t")
for stage,folder,expected in (("9rh","",1),("9qa","attempts",20)):
    root = ROOT.parent/stage
    held = root/folder
    submitted = {r["job"]:r for r in rows(held/"queue.tsv")}
    current = rows(root/"queue.tsv") + (list(submitted.values()) if folder else [])
    hosts = {r["job"]:r for r in rows(root/"scheduling/hosts.tsv")}
    failed = [r for r in rows(held/"receipts.tsv") if r["exit"]=="-3"]
    assert len(failed)==expected
    for r in failed:
        job = r["job"]
        assert r["state"]=="F" and r["elapsed"]=="-" and not (held/(job+".log.txt")).exists()
        initial = submitted[job]
        before,after = [report(held,job,s) for s in (".held",".after")]
        assert before.pop("job_state")=="H" and after.pop("job_state")=="F"
        assert before.pop("substate")=="20" and after.pop("substate")=="91"
        assert before.pop("comment")+" and terminated"==after.pop("comment")
        assert before==after and before["Hold_Types"]=="s" and before["run_count"]=="21"
        assert before["Resource_List.select"]==hosts[job]["selection"][7:]+":host=n097"
        assert hosts[job]["host"]=="n097" and r["queue"]==before["queue"]=="maggard"
        assert (r["started"],r["ended"])==(before["stime"],before["obittime"])
        name = "release" if stage=="9rh" else r["test"]
        new = min((q for q in current if q["test"]==name and int(q["job"])>int(job)), key=lambda q:int(q["job"]))
        assert new["job"]!=job and all(new[k]==initial[k] for k in ("script","variables"))
        assert hosts.get(new["job"],{}).get("host")!="n097"
        print(stage,job,r["test"],"n097",21,new["job"],new["queue"],sep="\t")
