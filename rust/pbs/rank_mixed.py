"""Check distributed mixed point observations against independent bond counts."""
import csv
from hashlib import sha256
from pathlib import Path
import shutil
import sys

import domain_coupled
from rank_regions import ROOT, BIN, invoke, table, merged, digest
from point_mixed_exchange import frame, load

KINDS = ("before","after","lead","trail","middle","last","oneway","double")
COLS = "stage case mode start end ranks threads balanced frames switches joins releases cross migrated reports pose counts labels transitions".split()


def expected(series):
    # A mixed join charges the replaced singleton slot once. The left
    # clock survives the join. Both clocks restart on a release.
    last = clock = diagonal = 0
    lifetimes = []
    for t in range(1,len(series)):
        if series[t] == series[t-1]:
            continue
        diagonal += (t-last)*(1+series[t])
        lifetimes.append(t-clock)
        if not series[t]:
            clock = t
        last = t
    return diagonal, sorted(lifetimes), last


def transitions(path, start, end, types, series):
    rows = iter(path.read_text().splitlines())
    result = {}
    for step in range(start,end+1):
        if step not in (start,end) and step%5:
            continue
        diagonal, times, _ = expected(series[:step+1])
        header = next(rows)
        assert header.startswith("time: ") and abs(float(header[6:])-step*1e-7)<1e-15
        assert next(rows).strip() == "transition matrix for each mol type:"
        for kind in types:
            assert next(rows)==kind
            for i in range(16):
                row = list(map(int,next(rows).split()))
                assert row == [diagonal if kind=="D" and i==0 else 0]+[0]*15, (path,step,kind,i,row,diagonal)
        assert next(rows).strip() == "lifetime for each mol type:"
        for kind in types:
            assert next(rows)==kind
            for i in range(16):
                assert next(rows)==f"size of the cluster:{i+1}"
                values = list(map(float,next(rows).split()))
                observed = [round(x*1e7) for x in values]
                assert all(abs(k*1e-7-x)<1e-15 for k,x in zip(observed,values))
                assert observed==(times if kind=="D" and i==0 else []), (path,step,kind,i,observed,times)
        result[step] = diagonal,times
    assert list(rows)==[]
    return result


def observe(path, n, start, end, prefix, shared, *, arrows=False):
    frames, pose = domain_coupled.frames(path,BIN/"nerdss-data",n,start,end,cache=False)
    counts = merged("counts",*(path/f"DATA/copy_numbers_time_{r}.dat" for r in range(n)))
    labels = merged("observables",*(path/f"DATA/observables_time_{r}.dat" for r in range(n)))
    events = [table(path/f"events-{r}.tsv") for r in range(n)]
    data = list(csv.reader(counts))[1:]
    obs = list(csv.DictReader(labels))
    assert all(len(v)==len(frames) for v in [data,*events])
    # A single label has a literal zero at step zero, other headers
    # begin with the first nonzero sample (#112, #384, #418).
    skipped = int(start==0 and not shared)
    assert len(obs)==len(frames)-skipped
    types = "ABCD"[:len(frames[start])]
    assert types in ("AB","ABCD")
    series = list(prefix)
    assert len(series)==start
    records = {}
    totals = [0]*5
    for i,(t,state) in enumerate(frames.items()):
        assert sorted(state)==list(range(len(types))) and all(p[0]==j for j,p in state.items())
        bonds = {(j,p[3]) for j,p in state.items() if p[3] is not None}
        assert not bonds or bonds=={(2,3),(3,2)}
        series.append(int(bool(bonds)))
        assert sum(map(int,data[i][1:]))==len(state)-series[t]
        assert abs(float(data[i][0])-t*1e-7)<1e-15
        values = {}
        if t or shared:
            row = obs[i-skipped]
            assert abs(float(row.pop(next(iter(row))))-t*1e-7)<1e-15
            values = {k.strip():int(v) for k,v in row.items()}
            if arrows:
                assert not shared and {"up", "back"} <= values.keys() and "net" not in values
            else:
                assert "net" in values and (len(values)==1)==shared
            if not t:
                assert values=={"net":0}, (path,values)
        if "bonds" in values:
            assert values["bonds"]==series[t]
        record = [part[i] for part in events]
        assert all(int(r["step"])==t for r in record)
        assert sum(int(r["dimers"]) for r in record)==series[t]
        if t!=start:
            changes = [sum(int(r[k]) for r in record) for k in ("associations","releases","cross","migrated_dimers")]
            assert changes[:2] == [int(series[t]>series[t-1]),int(series[t]<series[t-1])]
            for j,value in enumerate(changes,1):
                totals[j]+=value
            totals[0] += int(state[1][1]!=frames[t-1][1][1])
        records[t] = state,data[i],values
        manifest = path/f"restart-{t}/manifest"
        if manifest.exists():
            head = manifest.read_text().splitlines()[0].split()
            assert head[0]=="NRDM7" and int(head[2])==t and int(head[4])==n
            assert list(map(int,head[-len(types):]))==[0 if kind!="D" else expected(series)[2] for kind in types]
    report = path/"transition_matrix_time.dat"
    observations = transitions(report,start,end,types,series)
    return records,series,[len(frames),*totals,len(observations),pose,digest(counts),digest(labels),sha256(report.read_bytes()).hexdigest()]


def check(src, stage, case, out):
    seed = case[-1]
    shutil.copyfile(src/"parms.inp",src/"model.inp")
    fresh = ["-s",seed,"-c","initial.txt"]
    serial = invoke(src,"serial",[*fresh,"--export-cpp"],4)
    with (serial/"observables_time.dat").open() as f:
        baseline = list(csv.reader(f))[1:]
    if stage=="9rw":
        assert baseline[0]==["0","0"] and len(baseline)==5
    else:
        assert len(baseline)==4 and float(baseline[0][0])>0
    old = [frame(serial/"RESTARTS",t) for t in range(1,5)]
    prefix = [0]+[int(bool(f[0][1])) for f in old]
    native = ["-s",seed,"--import-native","serial/restart.rsdat"]
    text = ["-s",seed,"--import-cpp","serial/restart.dat"]
    resume = ["-r","pause/restart-6/manifest"]
    results = {}
    for name,args,start,end,n,threads,balance in [
        ("fresh",fresh,0,10,1,1,False),
        ("balanced",fresh,0,10,4,1,True),
        ("native",native,4,10,1,1,False),
        ("text",text,4,10,4,1,True),
        ("pause",native,4,6,2,2,False),
        ("resume",resume,6,10,4,1,False),
    ]:
        path = invoke(src,name,args,end,n,threads,balance)
        initial = results["pause"][1] if name=="resume" else prefix
        records,series,details = observe(path,n,start,end,initial[:start],stage=="9rw")
        if name=="fresh":
            with (serial/"restart.rsdat").open() as f:
                assert next(f).startswith("NERDSS-RS ")
                fingerprint = next(f).split()[0]
            assert (path/"restart-10/manifest").read_text().split()[1]==fingerprint
        if start==4:
            assert series[:5]==prefix and records[4][2]==old[-1][2], (case,name,records[4][2],old[-1][2])
        control = "fresh" if start==0 else "native"
        if name!=control:
            expected_frames,expected_series = results[control]
            for t,value in records.items():
                assert value==expected_frames[t], (case,name,t,value,expected_frames[t])
            assert series==expected_series[:end+1]
        results[name]=records,series
        out.writerow([stage,case,name,start,end,n,threads,int(balance),*details])
    return results


def main(shape):
    assert shape in ("box","sphere")
    sources = {}
    for stage in ("9rq","9rw"):
        folder = ROOT/stage
        folder.mkdir()
        sources[stage] = folder
        rows = load(folder,stage)
        assert len(rows)==640
    with (ROOT/(shape+".tsv")).open("x") as f:
        out = csv.writer(f,delimiter="\t",lineterminator="\n")
        out.writerow(COLS)
        for i,mode in enumerate(KINDS):
            case = f"{shape}-{mode}-{i%4+1}"
            both = [check(folder/case,stage,case,out) for stage,folder in sources.items()]
            for name,(records,series) in both[0].items():
                shared,values = both[1][name]
                assert series==values
                for t,(state,counts,labels) in records.items():
                    if not t:
                        assert shared[t]==(state,counts,{"net":0}) and not labels
                        continue
                    initial = int(mode in ("before","lead"))-int("down" in labels)
                    assert shared[t]==(state,counts,{"net":sum(labels.values())+initial}), (case,name,t,labels,shared[t][2])
            f.flush()
            print(case,"checked",len(both[0])*2)


if __name__=="__main__":
    assert __debug__
    main(sys.argv[2])
