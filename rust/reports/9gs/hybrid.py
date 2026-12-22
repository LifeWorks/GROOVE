"""Collect and verify the fixed four-core restart, placement and time controls."""
import argparse
import csv
from hashlib import sha256
from io import StringIO
from pathlib import Path
import re
from statistics import median

reports = Path(__file__).resolve().parents[1]
inputs = {
    "hybrid": {"results.tsv":"restarts.tsv", "manifest.sha256":"manifest.sha256",
               "binaries.sha256":"binaries.sha256"},
    "hybrid_nodes": {"results.tsv":"nodes.tsv", "hardware":"nodes.txt",
                     "allocation":"allocation.txt", "placement":"placement.txt"},
    "hybrid_scale": {"results.tsv":"scale.tsv", "hardware":"scale.txt"},
}
cases = ("states", "resident", "births", "routed", "rigid", "chain", "halo")
remote = ("resident", "births", "halo")


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


def layouts():
    for case in remote:
        yield "hybrid_nodes",case,2,2
    for rep in range(1,4):
        for shift in range(3):
            ranks = 1 << ((rep+shift-1)%3)
            yield "hybrid_scale",f"{rep}-{ranks}",ranks,4//ranks


def capture(directory, root):
    runs = {r["test"]:root/(r["job"]+".bcm11") for r in read(directory/"queue.tsv")}
    data = {}
    for test, fields in inputs.items():
        for name, dest in list(fields.items()) + [("job.log", test+".log.txt")]:
            data[dest] = (runs[test]/name).read_bytes()
    lines = ["job\tlayout\tranks\trank\tthreads\thost\tcpus"]
    for test, label, ranks, _ in layouts():
        for rank in range(ranks):
            sample = runs[test]/f"affinity-{label}.{rank}"
            lines.append("\t".join((test,label,sample.read_text().strip())))
    data["affinity.tsv"] = ("\n".join(lines)+"\n").encode()
    for name, content in data.items():
        target = directory/name
        if target.exists():
            assert target.read_bytes()==content, target
        else:
            target.write_bytes(content)


def cpus(values):
    result = []
    for term in values.split(","):
        numbers = list(map(int,term.split("-")))
        assert len(numbers) in (1,2) and numbers[0] <= numbers[-1]
        result.extend(range(numbers[0],numbers[-1]+1))
    assert len(result) == len(set(result))
    return set(result)


def placement(directory):
    allocation = (directory/"allocation.txt").read_text().splitlines()
    hosts = (directory/"placement.txt").read_text().split()
    assert len(hosts)==len(set(hosts))==len(allocation)==2
    assert sorted(line.split() for line in allocation) == [["2",h] for h in sorted(hosts)]
    hardware = (directory/"nodes.txt").read_text().splitlines()
    assert sorted(line.split(" Model name:")[0] for line in hardware) == sorted(hosts)
    assert "Model name:" in (directory/"scale.txt").read_text()
    affinity = read(directory/"affinity.tsv")
    assert len(affinity)==27
    single = set()
    for test, label, ranks, threads in layouts():
        assigned = set()
        for rank in range(ranks):
            row = affinity.pop(0)
            assert [row[x] for x in ("job","layout")] == [test,label]
            assert [int(row[x]) for x in ("ranks","rank","threads")] == [ranks,rank,threads]
            if test=="hybrid_nodes":
                assert row["host"] in hosts
            else:
                single.add(row["host"])
            cores = cpus(row["cpus"])
            assert len(cores)==threads
            assigned.update((row["host"],i) for i in cores)
        assert len(assigned)==4
        if test=="hybrid_nodes":
            assert {h for h,_ in assigned}==set(hosts)
    assert not affinity and len(single)==1
    print("P6 placements verified", sorted(hosts), sorted(single))


def validate(directory):
    queue = read(directory/"queue.tsv")
    receipts = read(directory/"receipts.tsv")
    assert [r["test"] for r in queue]==list(inputs) and len(receipts)==3
    rev, = {field.split("=",1)[1] for row in read(directory.parent/"queue.tsv")
            for field in row["variables"].split(",") if field.startswith("REVISION=")}
    for row, receipt in zip(queue,receipts):
        assert all(row[k]==receipt[k] for k in ("job","test","queue"))
        assert [receipt[k] for k in ("cores","exit","state")]==["4","0","F"]
        args = dict(v.split("=",1) for v in row["variables"].split(","))
        assert args["REVISION"]==rev
        if directory.parent.name=="9gc":
            assert args["DRIVER"] == rev
        test = row["test"]
        log = (directory/(test+".log.txt")).read_text().splitlines()
        assert log[:2]==["Testing "+rev,"Driver "+args["DRIVER"]] and log[-1]=="exit=0"
        if test=="hybrid":
            assert log[-2]=="Verified 21 hybrid restart comparisons and 7 returns to pure MPI"
        else:
            parent = queue[0]["job"]+".bcm11"
            assert args["HYBRID_JOB"]==parent and "Input "+parent in log
            assert all(exe+": OK" in log for exe in ("nerdss-rs","nerdss-rs-mpi","nerdss-rs-hybrid"))
    placement(directory)
    rows = read(directory/"restarts.tsv")
    assert [(r["case"],int(r["ranks"])) for r in rows] == [(c,n) for c in cases for n in (1,2,4)]
    hashes = {}
    for r in rows:
        assert int(r["ranks"])*int(r["threads"])==4
        assert re.fullmatch("[a-f0-9]{64}",r["sha256"])
        assert hashes.setdefault(r["case"],r["sha256"])==r["sha256"]
    assert hashes["states"]==hashes["resident"]==hashes["routed"]
    assert hashes["chain"]==hashes["halo"]
    nodes = read(directory/"nodes.tsv")
    assert [r["case"] for r in nodes]==list(remote)
    assert all(r["threads"]==r["ranks"]=="2" and r["sha256"]==hashes[r["case"]] for r in nodes)
    timing = read(directory/"scale.tsv")
    assert len({r["sha256"] for r in timing})==1
    assert [f"{r['repeat']}-{r['ranks']}" for r in timing] == [
        label for test,label,_,_ in layouts() if test=="hybrid_scale"]
    result = StringIO()
    out = csv.writer(result,delimiter="\t",lineterminator="\n")
    out.writerow("ranks threads cores repeats min_seconds median_seconds max_seconds".split())
    for ranks in (1,2,4):
        times = [float(r["seconds"]) for r in timing
                 if int(r["ranks"])==ranks and int(r["threads"])==4//ranks]
        assert len(times)==3 and min(times)>0
        out.writerow((ranks,4//ranks,4,len(times),min(times),median(times),max(times)))
    return result.getvalue()


def verify(stage,root):
    folder = reports/stage/"hybrid"
    if root:
        capture(folder,root)
    summary = validate(folder)
    if root:
        (folder/"summary.tsv").write_text(summary)
    assert (folder/"summary.tsv").read_text()==summary
    proof = "".join(sha256(p.read_bytes()).hexdigest()+"  "+p.name+"\n"
                    for p in sorted(folder.iterdir()) if p.name!="evidence.sha256")
    if root:
        (folder/"evidence.sha256").write_text(proof)
    assert (folder/"evidence.sha256").read_text()==proof
    print("P6 verified 21 restart comparisons, 7 MPI returns, 3 cross-node resumes and 9 timed runs")
    print(summary,end="")


if __name__=="__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("stage",choices=("9gb","9gc"))
    parser.add_argument("--capture",type=Path)
    args = parser.parse_args()
    if not __debug__:
        raise SystemExit("enable assertions")
    verify(args.stage,args.capture)
