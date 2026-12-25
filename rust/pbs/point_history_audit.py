"""Reconcile old and new distributed addition histories using only recorded ownership."""
import csv
from hashlib import sha256
from pathlib import Path
import struct
import sys

ROOT = Path(sys.argv[1])
REPORTS = Path("rust/reports")
OLD = "c8784b2ac791112439c9d98d45d93a3d12d8a158"
NEW = "7819e46c3574645f3af935060864472a6c8aa0a5"
CASES = [("box","domain_coupled_resume2",348718,349322),("sphere","domain_coupled_resume_sphere",348719,349323)]


def rows(file):
    with file.open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


def folder(stage, name, job, rev):
    f = REPORTS/stage
    row, = (r for r in rows(f/"queue.tsv") if r["test"] == name)
    receipt, = (r for r in rows(f/"receipts.tsv") if r["test"] == name)
    path = ROOT.parent/f"{job}.bcm11"
    assert receipt["job"] == row["job"] == str(job)
    assert row["variables"].split(",")[0] == "REVISION="+rev
    assert receipt["exit"] == "0" and receipt["state"] == "F"
    log = (path/"job.log").read_text().splitlines()
    assert log[0] == "Testing "+rev and log[-1] == "exit=0"
    if stage == "9pa":
        ref, = (r for r in rows(f/"comparison.tsv") if r["job"] == str(job) and r["file"] == "additions.tsv")
        assert sha256((path/"additions.tsv").read_bytes()).hexdigest() == ref["observed"]
    return path


def decode(src, row, t):
    path = src/"dynamic"/row["seed"]/row["case"]/f"restart-{t}"
    lines = (path/"manifest").read_text().splitlines()
    tag, *raw = lines[0].split()
    model,step,seed,n,*more = map(int,raw)
    v = int(tag[4:])
    assert tag == "NRDM"+str(v) and v in (4,5,6)
    assert seed == int(row["seed"]) and step == t and n == int(row["ranks"]) == len(lines)-1
    batches = more[2:-2] if v == 6 else []
    if batches:
        assert more[1] == len(batches)
    groups, peers, history = [],{},{}
    for owner in range(n):
        buf = (path/f"rank-{owner}.bin").read_bytes()
        assert buf[:5] == b"NRDS"+bytes([v])
        pos = 5

        def take(fmt="Q"):
            nonlocal pos
            record = struct.unpack_from("<"+fmt,buf,pos)
            pos += struct.calcsize("<"+fmt)
            return record

        assert take("5Q") == (model,t,seed,n,owner)
        assert list(take("Q"*len(more))) == more and take() == (0,)
        while pos < len(buf):
            size, = take()
            explicit = size == 0
            if explicit:
                size, = take()
            assert size in (1,2)
            group = [take("QQddd") for _ in range(size)]
            groups.append((owner,group))
            for i,(member,*_) in enumerate(group):
                assert member not in peers
                peers[member] = group[1-i][0] if size == 2 else None
            for _ in range(take()[0]):
                j,d,w = take("Qdd")
                i = group[0][0]
                assert size == 1 and i < j and (i,j) not in history
                history[i,j] = owner,d,w,take()[0] if explicit else 0
        assert pos == len(buf)
    assert len(peers) == more[-1]
    assert all(i in peers and j in peers and peers[i] is None for i,j in history)
    return (lines[0],groups,peers,batches),history


def check(shape,name,original,candidate,frames,removed):
    old = folder("9pa",name,original,OLD)
    new = folder("9qa",name,candidate,NEW)
    before,after = (rows(p/"additions.tsv") for p in (old,new))
    assert len(before) == len(after) == 288
    count = changed = 0
    for a,b in zip(before,after):
        if a["variant"] != "dynamic":
            assert a == b
            continue
        count += 1
        changed += a != b
        assert list(a) == list(b) and all(a[k] == b[k] for k in a if k not in ("history","new_peer"))
        start,end = int(a["first"]),int(a["last"])
        sums = [0]*4
        for t in range(min(start+1,end),end+1):
            ref,old_history = decode(old,a,t)
            now,history = decode(new,b,t)
            assert ref == now
            _,_,peers,starts = ref
            excluded = {k:value for k,value in old_history.items() if peers[k[1]] is not None}
            expected = {k:value for k,value in old_history.items() if k not in excluded}
            assert history == expected, (shape,a["case"],a["seed"],t)
            key = (shape,a["seed"],a["case"],t)
            first = starts[0] if starts else None
            for (i,j),(owner,d,w,source) in sorted(excluded.items()):
                assert i != peers[j] and j >= first
                removed.writerow([*key,owner,i,j,peers[j],d,w,source])
            subtotal = [v for h in (old_history,history) for v in (len(h),sum(first is not None and j>=first for i,j in h))]
            sums = [x+y for x,y in zip(sums,subtotal)]
            frames.writerow([*key,a["ranks"],len(peers),first if starts else "-",*subtotal,len(excluded)])
        assert sums == [int(row[k]) for row in (a,b) for k in ("history","new_peer")]
    assert count == 72 and changed == {"box":36,"sphere":35}[shape]
    print(shape,count,"dynamic segments,",changed,"changed totals")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    with (ROOT/"frames.tsv").open("w") as f, (ROOT/"removed.tsv").open("w") as g:
        frames, removed = [csv.writer(file,delimiter="\t",lineterminator="\n") for file in (f,g)]
        frames.writerow("shape seed case step ranks live batch old old_added new new_added removed".split())
        removed.writerow("shape seed case step rank owner peer partner distance weight channel".split())
        for case in CASES:
            check(*case,frames,removed)
            f.flush()
            g.flush()
