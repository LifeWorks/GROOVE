"""Compare the two point adapters with a mixture of binding and conversion products."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory
import csv
import itertools
import re
import tarfile
import sys

from point_contact_exchange import RUN, run, digest, incoming

REPORTS = Path("rust/reports")
MATCH = ("state","pose","labels","associations","rng")
COLS = ("case step bound own read cut native recut live peak_error "
        "state pose labels associations rng final_sha256 reason").split()


def frame(path, step=None):
    suffix = "" if step is None else str(step)
    raw = (path/f"restart{suffix}.dat").read_text()
    data = (path/f"rng_state{suffix}").read_bytes()
    assert len(data)==5000
    table = iter(raw.split("#All Molecules and coordinates")[1].split("#")[0].strip().splitlines())
    count,n = map(int,next(table).split())
    assert count == n
    states,xyz,links = [],[],{}
    for i in range(count):
        fields = next(table).split()
        assert fields[:2] == [str(i),"0"]
        next(table)
        center = list(map(float,next(table).split()))
        xyz.extend(center)
        free,bound,other = [next(table).split() for _ in range(3)]
        assert next(table).split()==["1"]
        site = next(table).split()
        assert fields[3] == site[2] and list(map(float,next(table).split()))==center
        states.append(tuple(site))
        if site[-1]=="1":
            assert free==["0"] and bound==["1","0"] and other[0]=="1"
            partner,rel,rev = map(int,next(table).split())
            assert partner==int(other[1]) and rel==0
            links[i] = (partner,rev)
        else:
            assert free==["1","0"] and bound==other==["0"]
        assert len({int(next(table).split()[0]) for _ in range(6)})==1
    assert list(table)==["0"]
    assert all(links[j]==(i,r) for i,(j,r) in links.items())
    items = raw.split("#Observables")[1].split("#")[0].strip().splitlines()
    assert int(items[0])==len(items)-1
    labels = {k:int(v) for k,v in (item.split() for item in items[1:])}
    total = int(raw.split("#counterArrays.NLoops .nCancels")[1].splitlines()[1].split()[7])
    return (states,links),xyz,labels,total,data[:4996]


def compare(a,b):
    error = max(abs(x-y) for x,y in zip(a[1],b[1]))
    return [int(a[i]==b[i] if i!=1 else error<=1e-10) for i in range(5)],error


def origin(root,src,case,t,full,frames,*,options=(),audit=None):
    left = frames[t]
    result = dict(case=case,step=t,bound=len(left[0][1])//2,own=0,read=0,cut=0,native=0,recut=0,reason="-")
    with TemporaryDirectory(dir=root) as tmp:
        dest = Path(tmp)
        try:
            own = run(src,dest/"own",10,incoming(full/"RESTARTS",t))
            result["own"] = int(digest(own/"restart.rsdat")==digest(full/"restart.rsdat"))
            instant = run(src,dest/"cut",t,incoming(src,t)+list(options))
            now = frame(instant)
            result["read"] = 1
            result["cut"] = int(left==now)
            if not result["cut"]:
                result["reason"] = ",".join(k for i,k in enumerate(MATCH) if left[i]!=now[i])
            result["live"] = next(int(s.split(" PC1 ")[1].split()[2])
                                  for s in (instant/"restart.dat").read_text().splitlines() if " PC1 " in s)
            resumed = run(src,dest/"resumed",10,incoming(src,t)+list(options))
            native = run(src,dest/"native",10,["-r",instant/"restart.rsdat"])
            recut = run(src,dest/"recut",10,["--import-cpp",instant/"restart.dat",
                                            "--cpp-rng",instant/"rng_state"])
            if audit is not None:
                audit(instant,resumed)
            final = digest(resumed/"restart.rsdat")
            result["final_sha256"] = final
            result["native"] = int(digest(native/"restart.rsdat")==final)
            result["recut"] = int(digest(recut/"restart.rsdat")==final)
            total = [0]*5
            peak = 0.
            for step in range(t+1,11):
                current = frame(resumed/"RESTARTS",step)
                values,error = compare(frames[step],current)
                peak = max(peak,error)
                for i,v in enumerate(values):
                    total[i] += v
            result.update(zip(MATCH,total))
            result["peak_error"] = peak
        except ValueError as exc:
            result["reason"] = str(exc).replace("\t"," ")
    return result


def load(root, stage="9rg"):
    assert stage in ("9rg","9rq","9rw")
    base = REPORTS/stage
    with (base/"archive.tsv").open() as f:
        rows = list(csv.DictReader(f,delimiter="\t"))
    with tarfile.open(base/"mixed.tar.gz","r|gz") as tar:
        for entry in tar:
            assert re.fullmatch(r"(?:box|sphere)-[a-z]+-[1-4]/(?:parms\.inp|[A-F]\.mol|initial\.txt|restart\d+\.dat|rng_state\d+)",entry.name)
            path = root/entry.name
            path.parent.mkdir(exist_ok=True)
            path.write_bytes(tar.extractfile(entry).read())
    return rows


def shared_counts(root, inputs):
    separate = root/"separate"
    separate.mkdir()
    load(separate,"9rq")
    with (RUN/"shared.tsv").open("x") as f:
        out = csv.writer(f,delimiter="\t",lineterminator="\n")
        out.writerow("case step initial up down net bonds free total".split())
        for case,(_,_,full,_) in inputs.items():
            src = separate/case
            control = run(src,src/"full",10,["-s",case[-1],"-c","initial.txt"])/"RESTARTS"
            kind = case.split("-")[1]
            initial = int(kind in ("before","lead"))
            for t in range(1,11):
                a = frame(control,t)
                b = frame(full/"RESTARTS",t)
                assert a[:2]==b[:2] and a[3:]==b[3:]
                up = a[2].get("up",0)
                down = a[2].get("down",1)-1
                bonds = a[2].get("bonds",0)
                free = initial+up+down
                net = a[2]["net"]
                total = net+bonds+free
                assert b[2]=={"net":total}, (case,t,a[2],b[2])
                raw = (full/f"RESTARTS/restart{t}.dat").read_text()
                assert raw.count(f" PS1 1 {free}\n")==1
                out.writerow((case,t,initial,up,down,net,bonds,free,total))


def main():
    failures = Counter()
    with TemporaryDirectory(dir="/tmp") as tmp,(RUN/"exchange.tsv").open("x") as f:
        root = Path(tmp)
        stage = sys.argv[2] if len(sys.argv)>2 else "9rg"
        rows = load(root,stage)
        out = csv.DictWriter(f,delimiter="\t",lineterminator="\n",fieldnames=COLS,restval="-")
        out.writeheader()
        inputs = {}
        for case,records in itertools.groupby(rows,key=lambda r:r["case"]):
            src = root/case
            full = run(src,src/"full",10,["-s",case[-1],"-c","initial.txt"])
            refs = {int(r["step"]):frame(src,r["step"]) for r in records}
            inputs[case] = src,case,full,refs
        if stage=="9rw":
            shared_counts(root,inputs)
        n = 0
        for occupied in (True,False):
            for src,case,full,refs in inputs.values():
                for t,left in refs.items():
                    if bool(left[0][1])!=occupied:
                        continue
                    result = origin(root,src,case,t,full,refs)
                    out.writerow(result)
                    n += 1
                    if not all(result[k] for k in ("own","read","cut","native","recut")):
                        reason = result["reason"]
                        if not failures[reason]:
                            print(case,t,reason)
                        failures[reason]+=1
                f.flush()
            occupied_count = 163 if stage=="9rg" else 183
            assert n == (occupied_count if occupied else 640)
            print(n,"cuts",dict(failures))
    assert not failures, failures


if __name__=="__main__":
    main()
