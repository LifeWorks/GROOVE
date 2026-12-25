"""Multiple template batches after stochastic population changes."""
from collections import Counter
import csv
from io import StringIO
import json
from math import pi
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

from domain_assembly_turnover_rates import base, rates
from domain_many_sinks import setup as original, start
from many_sources import Sources

scenarios = ("birth", "reverse", "separate", "triple")
files = ("hold","fast","D","EF","stop","restore")
widths = (2,4,5,3,7,2)
batches = ((3,3),(4,5,5,5))
# name, shape, threads, start, end, parent, file prefix, reference
runs = (
    ("one","1x1x1",1,0,1,None,0,None),
    ("four","2x2x1",1,0,1,None,0,"one"),
    ("fast","1x1x1",1,1,4,"one",2,None),
    ("many","2x1x2",1,1,4,"four",2,"fast"),
    ("d","1x2x1",2,4,4,"many",3,None),
    ("second","1x1x1",1,4,7,"fast",3,None),
    ("second_many","1x1x3",1,4,7,"d",3,"second"),
    ("ef","2x1x2",1,7,7,"second_many",4,None),
    ("off","1x2x1",2,7,7,"ef",5,None),
    ("immediate","1x1x3",1,7,7,"second",5,"off"),
    ("clear","1x1x1",1,7,10,"second",5,None),
    ("sparse","2x2x1",1,7,10,"off",5,"clear"),
    ("on","2x1x1",2,7,7,"off",6,None),
    ("final","1x1x1",1,7,10,"second",6,None),
    ("final_many","2x1x2",1,7,10,"on",6,"final"),
    ("tail","1x2x1",2,9,10,"final_many",6,None),
)
# cut, step, result to reproduce, number of files for continuation
cuts = (("many",4,"second",3), ("d",4,"second",3),
        ("second_many",7,"clear",5), ("ef",7,"final",6),
        ("off",7,"clear",5), ("on",7,"final",6), ("final_many",9,"tail",6))
inputs = ["model.inp","coords",*(x+".mol" for x in "ABCDEF"),*(k+".inp" for k in files)]


class Tracker(Sources):
    def __init__(self, scenario, labels):
        super().__init__(1,scenario)
        self.labels = labels
        self.batch_starts = []
        self.initial = start(labels)[0][-1]

    def member(self,i):
        kind = self.issued[i]
        return kind, widths[kind]

    def schema(self):
        def items(types):
            return ",".join(f"{k}:{widths[k]}" for k in types) or "-"
        return items(self.sources),items(self.sinks)

    def bond(self,i,a,j,b):
        ends = {(self.issued[i],a),(self.issued[j],b)}
        return super().bond(i,a,j,b) or any(ends == {(0,0),(k,1)} for k in (3,4,5))

    def insert(self):
        idx = len(self.batch_starts)
        self.batch_starts.append(len(self.issued))
        self.issued.extend(batches[idx])
        if idx == 0:
            self.creation[3] = self.removal[3] = "netD"
            self.initial["netD"] = 2
        else:
            self.creation[4] = "bornE"
            self.removal[5] = "leftF"
            self.initial.update(bornE=1, leftF=3)
        self.sources += (3+idx,)
        self.sinks += (3 if idx == 0 else 5,)
        self.labels.update({k:k for k in self.initial})

    def verify(self,state):
        live,bound,allocated,edges,counters = state
        assert len(self.issued) >= allocated and not any(live.values())
        assert bound <= live.keys() and len(bound) == 2*edges
        expected = self.initial.copy()
        declared = Counter([0,1,2])
        for batch in batches[:len(self.batch_starts)]:
            declared.update(batch)
        issued = Counter(self.issued[:allocated])
        present = Counter(self.issued[i] for i in live)
        for kind,label in self.creation.items():
            expected[label] += issued[kind]-declared[kind]
        for kind,label in self.removal.items():
            expected[label] -= issued[kind]-present[kind]
        assert all(issued[k] == present[k] for k in issued if k not in self.sinks)
        assert counters == expected, (counters,expected)


def prepare(folder, scenario, sphere):
    _,labels = original(folder,1,scenario,sphere)
    helper = Tracker(scenario,labels.copy())
    volume = 4*pi*25**3/3 if sphere else 42**3
    parent = (folder/"model.inp").read_text()
    ab = "A(a1) + B(b2) <-> A(a1!1).B(b2!1)"
    rule = ab + parent.split(ab)[1].split("    observeLabel = bound")[0]+"    observeLabel = bound\n"
    points = {}
    for kind,name in enumerate("DEF",3):
        mol = (base.templates/"hetTrimer/B.mol").read_text()
        mol = mol.replace("Name = B", "Name = "+name).replace("countTransition = true","countTransition = false")
        extra = base.extras[:widths[kind]-2]
        mol = mol.replace("# bonds","\n".join(extra+["# bonds"]))
        (folder/(name+".mol")).write_text(mol)
        points[kind] = name+"("+",".join(["b1","b2",*(s.split()[0] for s in extra)])+")"
    for change in ("D","EF"):
        helper.insert()
        kinds = (3,) if change == "D" else (4,5)
        entries = ["start molecules"]
        for k in kinds:
            entries.append(f"{'ABCDEF'[k]} : {(2,1,3)[k-3]}")
        entries.extend(["end molecules", "start reactions"])
        for k in kinds:
            entries.append(rule.replace("B(","ABCDEF"[k]+"("))
        source,sink = helper.sources[-1],helper.sinks[-1]
        for step, edit in [(1,None),(2,"stop"),(3,"restore")]:
            mean,loss = rates[step][2:4]
            created = helper.mean(source,mean)/(0.6022*volume*3e-7)
            removed = loss/2**helper.sinks.index(sink)
            add = f"0 -> {points[source]}\n    rate = {created}"
            drop = f"{points[sink]} -> 0\n    rate = {removed}"
            if edit is None:
                entries.extend([add, "    observeLabel = "+helper.creation[source],
                                drop,"    observeLabel = "+helper.removal[sink],"end reactions",""])
                (folder/(change+".inp")).write_text("\n".join(entries))
            else:
                path = folder/(edit+".inp")
                path.write_text(path.read_text().replace("end reactions",drop+"\n"+add+"\nend reactions"))
    return labels


def at_prefix(scenario,labels,issued,starts):
    mix = Tracker(scenario,labels.copy())
    for at in starts:
        mix.issued = issued[:at]
        mix.insert()
        assert mix.issued == issued[:len(mix.issued)]
    mix.issued = issued.copy()
    return mix


def append(mix,record,length):
    state,kept,checksum = record
    states,bound,allocated,edges,counts = state
    assert len(mix.issued) == allocated
    while len(mix.batch_starts) < min(2,max(0,length-2)):
        mix.insert()
        states = dict(states)
        states.update(dict.fromkeys(range(allocated,len(mix.issued)),0))
        counts = {**mix.initial,**counts}
        allocated = len(mix.issued)
        state,checksum = (states,bound,allocated,edges,counts),""
    mix.verify(state)
    return state,kept,checksum


def evaluate(folder,tag,shape,workers,first,last,parent,length,mix,record,history,writers):
    trace = {first:append(mix,record,length)}
    hierarchical = tag.endswith("_many") or tag.startswith("replay")
    dest,n = base.run(folder,first,last,tag,shape,workers,parent,files[:length],hierarchical=hierarchical)
    rate = rates[{0:0,2:1,3:1,4:1,5:2,6:3}[length]][2:4]
    merged,_ = base.physical("replace",mix.labels,dest,n,first,last,trace,history,rates=rate,
                             prior=writers.values(),mixture=mix)
    for t in range(min(first+1,last),last+1):
        meta = (dest/f"restart-{t}/manifest").read_text().splitlines()[0].split()
        writer,step,seed,end,ranks,prior,live,*at = map(int,meta[1:])
        assert at == mix.batch_starts and writers.setdefault(length,writer) == writer
        assert len(set(writers.values())) == len(writers)
        state,kept,_ = trace[t]
        mix.verify(state)
        if t > first or not kept:
            assert writer == prior
    if first == last:
        assert not merged["changes"]
    digests = [base.digest(merged[k]) for k in base.outputs]
    return trace,digests,n

def save(saved,folder,relative):
    saved.writestr(ZipInfo(folder.name+"/"+relative),(folder/relative).read_bytes(),compress_type=ZIP_DEFLATED)


def produce(folder,scenario,sphere,saved,report,history):
    labels = prepare(folder,scenario,sphere)
    completed, writers = {}, {}
    for path in inputs:
        save(saved,folder,path)
    for tag,shape,workers,first,last,parent,length,ref in runs:
        if parent is None:
            mix = Tracker(scenario,labels.copy())
            record = start(labels)
        else:
            trail,old,_ = completed[parent]
            record = trail[first]
            mix = at_prefix(scenario,labels,old.issued[:record[0][2]],old.batch_starts)
        trace,digests,ranks = evaluate(folder,tag,shape,workers,first,last,parent,length,mix,record,history,writers)
        if ref:
            before,other,expected = completed[ref]
            assert (digests,mix.issued,mix.batch_starts) == (expected,other.issued,other.batch_starts)
            assert all(trace[t] == before[t] for t in range(min(first+1,last),last+1))
        if tag == "tail":
            assert trace == {t:completed["final"][0][t] for t in (9,10)}
        completed[tag] = trace,mix,digests
        state = trace[last][0]
        report.writerow([folder.name,tag,ranks,workers,first,last,length,writers[length],len(mix.issued),
                         len(state[0]),",".join(map(str,mix.batch_starts)) or "-",*digests])
        if tag == "fast":
            assert len(mix.issued)>3
        if tag == "second":
            assert len(mix.issued)>mix.batch_starts[0]+2
        if tag == "clear":
            assert not any(mix.issued[i] == 5 for i in state[0])
        if tag == "final":
            assert len(state[0]) > len(completed["clear"][0][last][0][0])
            assert len(mix.issued) > mix.batch_starts[1]+4
        for name,t,_,_ in cuts:
            if tag != name:
                continue
            for file in ["manifest",*(f"rank-{k}.bin" for k in range(ranks))]:
                save(saved,folder,f"{tag}/restart-{t}/{file}")
            live,_,allocated,bonds,_ = trace[t][0]
            info = {"issued":mix.issued[:allocated], "starts":mix.batch_starts,
                    "live":sorted(live), "bonds":bonds, "components":trace[t][-1]}
            saved.writestr(ZipInfo(folder.name+"/"+tag+".json"),json.dumps(info,sort_keys=True),
                           compress_type=ZIP_DEFLATED)


def replay(folder,scenario,sphere,saved,records,parts,report):
    labels = prepare(folder,scenario,sphere)
    for path in inputs:
        assert saved.read(folder.name+"/"+path) == (folder/path).read_bytes()
    writers = {int(row["prefix"]):int(row["writer"]) for row in records.values()}
    assert len(writers) == len(set(writers.values())) == 6
    for name,t,reference,length in cuts:
        n = int(records[name]["ranks"])
        (folder/name/f"restart-{t}").mkdir(parents=True)
        for file in ["manifest",*(f"rank-{k}.bin" for k in range(n))]:
            path = f"{name}/restart-{t}/{file}"
            (folder/path).write_bytes(saved.read(folder.name+"/"+path))
        expected = json.loads(saved.read(folder.name+"/"+name+".json"))
        issued,starts = expected["issued"],expected["starts"]
        mix = at_prefix(scenario,labels,issued,starts)
        writer,states,bound,counters,kept,checksum = base.inspect(
            folder/name,t,n,mix.width,mix.labels,len(issued),set(expected["live"]),
            expected["bonds"],prior=writers.values(),mixture=mix)
        assert str(writer) == records[name]["writer"]
        assert checksum == expected["components"] == parts[name,t]["components"]
        state = states,bound,len(issued),expected["bonds"],counters
        mix.verify(state)
        stop = int(records[reference]["end"])
        for shape,workers in (("1x1x1",1),("1x2x1",2),("2x2x1",1)):
            mix = at_prefix(scenario,labels,issued,starts)
            tag = "replay_"+name+"_"+shape
            trace,digests,ranks = evaluate(folder,tag,shape,workers,t,stop,name,length,mix,
                                           (state,kept,checksum),csv.writer(StringIO()),writers)
            assert digests == [records[reference][k] for k in base.outputs]
            for step in range(t+1,stop+1):
                assert trace[step][-1] == parts[reference,step]["components"]
            report.writerow([folder.name,name,t,reference,stop,ranks,workers,stop-t,len(digests)])


def main(saved,review):
    if review:
        old = base.table(review/"segments.tsv")
        details = base.table(review/"components.tsv")
        assert len(old) == 8*len(runs)
        assert len(details) == 8*sum(max(1,last-first) for _,_,_,first,last,*_ in runs)
        summary = (base.root/"summary.tsv").open("w")
        report = csv.writer(summary,delimiter="\t",lineterminator="\n")
        report.writerow("case cut step reference end ranks threads components outputs".split())
    else:
        summary = (base.root/"segments.tsv").open("w")
        detail = (base.root/"components.tsv").open("w")
        report = csv.writer(summary,delimiter="\t",lineterminator="\n")
        history = csv.writer(detail,delimiter="\t",lineterminator="\n")
        report.writerow("case run ranks threads start end prefix writer allocated live batches".split()+list(base.outputs))
        history.writerow("case run step writer allocated live created removed bonds bound active retained components".split())
    for sphere in (False,True):
        for scenario in scenarios:
            folder = base.root/(scenario+("_sphere" if sphere else "_box"))
            if review:
                paths = {r["run"]:r for r in old if r["case"] == folder.name}
                pieces = {(r["run"],int(r["step"])):r for r in details if r["case"] == folder.name}
                replay(folder,scenario,sphere,saved,paths,pieces,report)
            else:
                produce(folder,scenario,sphere,saved,report,history)
                detail.flush()
            summary.flush()
    if not review:
        detail.close()
    summary.close()
    print(8*len(cuts)*3 if review else 8*len(runs),"rigid batch replays" if review else "rigid batch segments")


if __name__ == "__main__":
    import os
    if not __debug__:
        raise SystemExit("enable assertions")
    review = Path("rust/reports/9ki") if os.getenv("BATCH_REPLAY") == "1" else None
    with ZipFile((review or base.root)/"cuts.zip","r" if review else "x") as saved:
        main(saved,review)
