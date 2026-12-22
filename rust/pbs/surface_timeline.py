"""Carry four independent site populations through three changes of release policy."""
from itertools import product
import csv
from hashlib import sha256
import os
import shutil
from subprocess import TimeoutExpired
import traceback

from site_switch import cpp, root, rust
from surface_cycles import inputs, profiles, stream, delta, events
from surface_sequence import kinds, run


def edits(folder,initial):
    names = list(profiles)
    at = names.index(initial) if initial!="drain" else names.index("held")
    changes = names[at+1:]+names[:at+1]
    if initial=="drain":
        changes = ["park","drain","rapid"]
    formulas = [s.strip() for s in (folder/"model.inp").read_text().splitlines() if "<->" in s and "M(m)" in s]
    assert [line[0] for line in formulas]==list(kinds)
    for name in changes:
        on = "1e7" if name in names else "0"
        off = profiles.get(name,["0" if name=="park" else "1e12"]*4)
        body = "start reactions\n"
        for formula,rate in zip(formulas,off):
            body += f"    {formula}\n    onRate3Dka = {on}\n    offRatekb = {rate}\n"
        (folder/name).write_text(body+"end reactions\n")
    return changes


def turnover(parts,commands,copies,capacity):
    # Apply the observed actions to the last occupancy before each edit.
    held,ever = set(),set()
    totals = []
    for phase,(data,actions) in enumerate(parts):
        catches = breaks = repeat = 0
        first = min(data[1])
        for step,values in data[1].items():
            for tag,action,label,idx,site,m,j,ms in actions:
                if tag!=f"ITR:{step}":
                    continue
                index = int(idx)
                assert step>first and (site,m,j,ms)==("1","M","0","0")
                assert 1<=index<=4*copies and label==kinds[(index-1)//copies]
                if action=="BOND":
                    assert index not in held
                    held.add(index)
                    repeat += index in ever
                    ever.add(index)
                    catches += 1
                else:
                    assert action=="BREAK" and index in held
                    held.remove(index)
                    breaks += 1
            assert capacity==values[0]+len(held)
            assert [values[k] for k in (9,11,13,16)]==[
                sum((i-1)//copies==t for i in held) for t in range(4)]
        assert len(actions)==catches+breaks
        if phase>0:
            name = commands[phase-1]
            if name=="park":
                assert not actions
            if name=="drain":
                assert catches==0 and not held
            if name=="held":
                assert not any(a[1]=="BREAK" and a[2] in "AC" for a in actions)
            if name=="mixed":
                assert not any(a[1]=="BREAK" and a[2]=="D" for a in actions)
        totals.append((len(held),catches,breaks,repeat))
    return totals


def check(shape,copies,policy,seed):
    d = root/f"{shape}-{copies}-{policy}-{seed}"
    capacity = inputs(d,shape,copies,"held" if policy=="drain" else policy)
    commands = edits(d,policy)
    start = ["-c","start.txt","-s",str(seed)]
    run(d,"cpp",[cpp,"-f","model.inp",*start])

    def solve(label,phase,source,end):
        cmd = [rust,"-f","model.inp","--serial-neighbors"]
        for path in commands[:phase]:
            cmd += ["-a",path]
        run(d,label,[*cmd,*source,"--until",str(end),"--export-cpp","--out",label])
        return d/label

    def native(p):
        return ["-r",p/"restart.rsdat"]

    def marked(p):
        return ["--import-cpp",p/"restart.dat","--cpp-rng",p/"rng_state"]

    def raw(p,step,phase):
        return ["--import-cpp",p/f"RESTARTS/restart{step}.dat","--cpp-rng",
                p/f"RESTARTS/rng_state{step}","--cpp-stage",str(phase)]

    def subset(data,end):
        return (data[0],*({k:v for k,v in rows.items() if k<=end} for rows in data[1:]))

    def state(folder):
        return (folder/"restart.rsdat").read_bytes()

    def stats(folder,begin,end):
        return stream(folder,capacity,copies,begin,end)

    def verify(want,source,begin,end):
        assert delta(stats(want,begin,end),stats(source,begin,end))==["-"]*3,(want,source)
        assert events(want)==events(source)

    def returned(cut,begin,phase):
        dest = d/f"back{phase}"
        dest.mkdir()
        for path in ("restart.dat","rng_state"):
            shutil.copy(cut/path,dest)
        run(dest,"cpp",[cpp,"-r","restart.dat","-s",str(seed)])
        return dest,stream(dest,capacity,copies,begin,10,True)

    prior = solve("part0",0,start,1)
    parts = [(stats(prior,0,1),events(prior))]
    previous = d
    stock = stream(d,capacity,copies,0,10,True)
    assert delta(stock,parts[0][0])==["-"]*3
    comparable = True
    outcomes = []
    for phase,(begin,end) in enumerate(((1,4),(4,7),(7,10)),1):
        edited = solve(f"edit{phase}",phase,native(prior),begin)
        assert not events(edited)
        immediate = stats(edited,begin,begin)
        assert delta(parts[-1][0],immediate)==["-"]*3
        assert (prior/"rng_state").read_bytes()==(edited/"rng_state").read_bytes()
        direct = solve(f"part{phase}",phase,native(prior),end)
        part = stats(direct,begin,end)
        parts.append((part,events(direct)))
        cut = solve(f"native{phase}",phase,native(edited),end)
        assert state(cut)==state(direct)
        verify(direct,cut,begin,end)
        for name,folder in (("before",prior),("after",edited)):
            result = solve(name+str(phase),phase,marked(folder),end)
            verify(direct,result,begin,end)
        raw_xyz = "-"
        if comparable:
            result = solve(f"old{phase}",phase,raw(previous,begin,phase-1),end)
            count,raw_xyz,rng = delta(part,stats(result,begin,end))
            assert count==rng=="-" and events(direct)==events(result)
        previous,stock = returned(edited,begin,phase)
        first = delta(part,subset(stock,end))
        version = state(edited).split()[1].decode()
        outcomes.append([phase,commands[phase-1],begin,end,version,int(comparable),
                         *first,raw_xyz,sha256(state(direct)).hexdigest()])
        comparable = first[0]==first[2]=="-"
        prior = direct
    numbers = turnover(parts,commands,copies,capacity)
    with (d/"edits.tsv").open("w") as out:
        writer = csv.writer(out,delimiter="\t",lineterminator="\n")
        writer.writerow("phase profile start end version old count xyz rng raw_xyz sha held captures breaks repeats".split())
        for row,metrics in zip(outcomes,numbers[1:]):
            writer.writerow([*row,*metrics])
    score = sum(row[6:10]==["-"]*4 and row[5] for row in outcomes)
    return [",".join(str(row[0]) for row in numbers),*[sum(row[i] for row in numbers) for i in (1,2,3)],
            sum(row[5] for row in outcomes),score,sha256(state(prior)).hexdigest()]


if __name__=="__main__":
    grid = list(product(("box","sphere"),(1,4),[*profiles,"drain"],(123,61,17,23)))
    if os.getenv("TIMELINE_PILOT")=="1":
        grid = [row for row in grid if row[1]==1 and row[3]==123]
    with (root/"surface_timeline.tsv").open("w") as out:
        writer = csv.writer(out,delimiter="\t",lineterminator="\n")
        writer.writerow("shape copies policy seed held captures breaks repeats originals exact final".split())
        matched = 0
        for key in grid:
            try:
                row = check(*key)
            except (AssertionError,RuntimeError,TimeoutExpired):
                traceback.print_exc()
                row = ["failed"]*7
            writer.writerow([*key,*row])
            out.flush()
            print(*key,*row[:-1])
            matched += row[-2]==3
        assert matched==len(grid),matched
