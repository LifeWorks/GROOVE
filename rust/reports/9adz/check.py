"""Validate the measured programs, pinned workloads, original series and timing summaries."""
import csv
from collections import defaultdict
from hashlib import sha256
import math
from pathlib import Path
import statistics

here = Path(__file__).resolve().parent
job = "376277"


def rows(path):
    with (here/path).open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


def inputs(prefix):
    return {(r["group"],r["file"]):r["sha256"] for r in rows(prefix+".input-hashes.tsv")}


def checks():
    for line in (here/"logs.sha256").read_text().splitlines():
        digest,name = line.split("  ",1)
        assert sha256((here/name).read_bytes()).hexdigest()==digest, name
    receipt, = rows("receipts.tsv")
    assert (receipt["job"],receipt["state"],receipt["exit"])==(job,"F","0")
    full = (here/(job+".log.txt")).read_text()
    assert "REUSE 376274.bcm11 GROOVE eccdb633ed0b7a7b124c8da425595e59d02984ee " in full
    assert "REUSE 376250.bcm11 GROOVE 54e402c125e6ea11ef579b867d6e775f1c50fd1a " in full
    assert full.rstrip().endswith("exit=0")
    manifest = inputs(job)
    original = inputs("../9ady/376274")
    assert manifest == {**original, ("engine","prior"):inputs("../9adp/376250")["engine","rust"]}
    digest = manifest["engine","rust"]
    assert digest in (here.parent/"9adw/376267.binaries.sha256").read_text()
    assert digest in (here.parent/"9adx/376268.log.txt").read_text()
    def stamp(row):
        return (row["counts_sha256"],row["final_sha256"],row["raw_frames"],row["final_row"])
    reference = {(r["case"],r["engine"]):stamp(r) for r in rows("../9ady/376274.cpu.tsv")}
    reference.update({(r["case"],"prior"):stamp(r) for r in rows("../9adp/376250.cpu.tsv")
                      if r["engine"]=="rust"})
    assert len(reference)==11
    data = rows(job+".cpu.tsv")
    assert len(data)==44 and len({r["cpu"] for r in data})==1
    elapsed = defaultdict(list)
    used = defaultdict(list)
    rotation = defaultdict(list)
    for r in data:
        key = r["case"], r["engine"]
        assert stamp(r)==reference[key], key
        assert r["exit"]=="0" and int(r["wall_ns"])>0
        assert int(r["user_us"])>0 and int(r["sys_us"])>=0
        assert int(r["steps"])==dict(planar=2000,sphere=1000,catalyst=12000)[key[0]]
        block=int(r["block"])
        rotation[key[0],block].append((int(r["order"]),key[1]))
        if block:
            elapsed[key].append(int(r["wall_ns"])/1e9)
            used[key].append((int(r["user_us"])+int(r["sys_us"]))/1e6)
    for case in ("planar","sphere","catalyst"):
        original_order = ["cpp","rust"] if case=="catalyst" else ["cpp","rust","old"]
        for block in range(4):
            shift = max(block-1,0)%len(original_order)
            order = original_order[shift:]+original_order[:shift]
            order.insert(order.index("rust")+int(block%2==0),"prior")
            assert rotation[case,block]==list(enumerate(order))
    summary = rows(job+".summary.tsv")
    assert len(summary)==len(reference)==len(elapsed)
    assert {(r["case"],r["engine"]) for r in summary}==set(reference)
    for r in summary:
        k = r["case"],r["engine"]
        samples = elapsed[k]
        assert len(samples)==int(r["runs"])==3
        center = statistics.median(samples)
        assert [float(r[name]) for name in ("min_s","median_s","max_s")]==[min(samples),center,max(samples)]
        ratio = statistics.median(elapsed[k[0],"cpp"])/center
        assert math.isclose(ratio,float(r["cpp_over_engine"]),rel_tol=1e-14)
        print(*k,"median wall",round(center,6),"CPU",round(statistics.median(used[k]),6))
    print("44 exits, 4 pinned binaries, 11 original output pairs, 3 rotations on one CPU")


if __name__=="__main__":
    checks()
