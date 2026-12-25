"""Point turnover with two template batches and three intervening new products."""
import csv
from itertools import product
import os

from point_inputs import prepare
from rank_regions import ROOT, digest, invoke, merged, table

sphere = os.environ.get("SPHERE","0") == "1"
files = ("cd_new","e","re","f","ef","release")
stages = [sum((["-a",name+".inp"] for name in files[:n]),[]) for n in range(len(files)+1)]


def setup(case,loss,seed):
    folder = ROOT/f"{case}-{loss}-{seed}"
    prepare(folder,case,"add-first",sphere=sphere,dynamic=True)
    model = folder/"model.inp"
    text = model.read_text().replace("restartWrite = 10","restartWrite = 1")
    text = text.replace("end molecules","    C : 1\n    D : 1\nend molecules")
    if loss:
        text = text.replace("end reactions","    RNA(a) -> NULL\n    rate = 1e9\nend reactions")
    model.write_text(text)
    coords = (folder/"contact.txt").read_text().rstrip()+"\n"
    coords += "".join(f"ATOM  {i:5} COM    {k} {i:5}    {x:8.3f}{140.:8.3f}{0.:8.3f}\n"
                      for i,k,x in ((3,"C",-1),(4,"D",1)))
    (folder/"coords").write_text(coords)
    for k in "EF":
        (folder/(k+".mol")).write_text((folder/"R.mol").read_text().replace("Name    = R","Name    = "+k))
        (folder/(k.lower()+".inp")).write_text(f"start molecules\n{k} : 2\nend molecules\n")
    for name,a,b in (("cd_new","C","D"),("re","R","E"),("ef","E","F"),("release","C","D")):
        rates = "onRate3Dka=0\noffRatekb=1e9" if name == "release" else "onRate3Dka=1e10\noffRatekb=0\nsigma=2"
        (folder/(name+".inp")).write_text(f"start reactions\n{a}(r)+{b}(r)<->{a}(r!1).{b}(r!1)\n{rates}\nend reactions\n")
    invoke(folder,"parent",["-s",str(seed),"-c","coords","--export-cpp"],0)
    return folder


def edits(rows,key):
    items = [int(i) for r in rows if r[key]!="-" for i in r[key].split(",")]
    assert len(items) == len(set(items))
    return set(items)


def check(dest,n,start,end,previous,batches):
    live,allocated,ranges = previous
    live,ranges = dict(live),list(ranges)
    for kind in range(5+len(ranges),5+batches):
        ranges.append(allocated)
        live.update({allocated:kind,allocated+1:kind})
        allocated += 2
    domains = merged("domains","--ranks",n,dest)
    counts = merged("counts",*(dest/f"DATA/copy_numbers_time_{i}.dat" for i in range(n)))
    by_step = {t:{} for t in range(start,end+1)}
    for row in csv.DictReader(domains,delimiter="\t"):
        poses = by_step[int(row["step"])]
        idx = int(row["id"])
        assert idx not in poses
        poses[idx] = row
    events = [table(dest/f"events-{r}.tsv") for r in range(n)]
    assert all(len(e) == end-start+1 for e in events)
    stats = [0]*5
    trace = []
    assert len(counts) == end-start+2
    for t,rows in enumerate(zip(*events),start):
        assert {int(r["step"]) for r in rows} == {t}
        born,lost = edits(rows,"created_ids"),edits(rows,"removed_ids")
        assert not (t == start and (born or lost))
        assert born == set(range(allocated,allocated+len(born)))
        for i in lost:
            assert live.pop(i) == 2
        live.update(dict.fromkeys(born,2))
        allocated += len(born)
        assert {int(r["allocated"]) for r in rows} == {allocated}
        pose = by_step[t]
        assert {i:int(p["kind"]) for i,p in pose.items()} == live
        assert sum(int(r["particles"]) for r in rows) == len(live)
        bonds = set()
        for i,p in pose.items():
            if p["partner"] != "-":
                j = int(p["partner"])
                assert pose[j]["partner"] == str(i)
                bonds.add(tuple(sorted((i,j))))
        assert sum(int(r["dimers"]) for r in rows) == len(bonds)
        trace.append(int((2,3) in bonds))
        for i,x in enumerate((len(born),len(lost),*(sum(int(r[k]) for r in rows)
                               for k in ("cross","releases","migrated_dimers")))):
            stats[i] += x
    header = (dest/f"restart-{end}/manifest").read_text().splitlines()[0].split()
    assert list(map(int,header[-2:])) == [allocated,len(live)]
    if batches:
        assert header[0] == "NRDM6" and list(map(int,header[6:-2])) == [batches,*ranges]
    else:
        assert header[0] == "NRDM4"
    return (live,allocated,ranges),stats,"".join(map(str,trace)),digest(domains),digest(counts)


def trial(case,loss,seed,out):
    folder = setup(case,loss,seed)
    state = {"origin":({0:0,1:1,2:3,3:4},4,[])}
    records = {}
    for label,source,start,end,stage,n,threads,control in (
            ("one","origin",0,3,1,1,1,None),("four","origin",0,3,1,4,1,"one"),
            ("e","one",3,3,2,2,2,None),("re","e",3,3,3,4,1,None),
            ("middle","one",3,6,3,1,1,None),("distributed","re",3,6,3,4,1,"middle"),
            ("direct","four",3,6,3,2,2,"middle"),
            ("f","distributed",6,6,4,4,1,None),("ef","f",6,6,5,2,2,None),
            ("tail","middle",6,10,6,1,1,None),("hybrid","ef",6,10,6,2,2,"tail"),
            ("many","direct",6,10,6,4,1,"tail"),("final","many",10,10,6,2,2,None)):
        if source == "origin":
            args = (["--import-native","parent/restart.rsdat"] if label == "one" else
                    ["--import-cpp","parent/restart.dat"])+["-s",str(seed)]
        else:
            args = ["-r",f"{source}/restart-{start}/manifest"]
        dest = invoke(folder,label,args+stages[stage],end,n,threads,n>1 and label not in ("e","many"))
        batches = int(stage >= 2)+int(stage >= 4)
        result = check(dest,n,start,end,state[source],batches)
        state[label],stats,trace,poses,counts = result
        live,issued,ranges = state[label]
        if control:
            assert state[label] == state[control]
            assert (stats[:2],trace,poses,counts) == records[control]
        assert all(t == "0" or i>0 for i,t in enumerate(trace,start))
        if label == "tail":
            assert "1" not in trace[1:]
        records[label] = stats[:2],trace,poses,counts
        out.writerow([case,loss,seed,label,n,threads,start,end,stage,len(live),issued,
                      ",".join(map(str,ranges)) or "-",*stats,trace,poses,counts])
        print(case,loss,seed,label,issued,trace,flush=True)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    with (ROOT/"segments.tsv").open("w") as stream:
        out = csv.writer(stream,delimiter="\t",lineterminator="\n")
        out.writerow("case loss seed part ranks threads start end stage live issued ranges created removed cross releases migrated cd domains counts".split())
        for key in product(("parent","bound_parent"),(0,1),(1,17,123)):
            trial(*key,out)
            stream.flush()
    rows = table(ROOT/"segments.tsv")
    assert len(rows) == 13*12
    assert any("1" in r["cd"] and int(r["cross"]) for r in rows if r["part"] == "four")
    assert any(int(r["removed"]) > 0 for r in rows if r["loss"] == "1")
    assert all(int(r["removed"]) == 0 for r in rows if r["loss"] == "0")
