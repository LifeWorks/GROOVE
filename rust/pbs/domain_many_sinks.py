"""Reconcile multiple rigid loss types and changing MPI grids."""
import csv
import math
import os
import re

several = os.getenv("MANY_SOURCES") == "1"
if several:
    from many_sources import prepare, scenarios
else:
    from many_sinks import prepare, scenarios
from domain_assembly_turnover_rates import base, edits, rates, runs


def setup(folder, target, scenario, sphere):
    _, mix, labels = prepare(folder,target,scenario,sphere,False)
    volume = 4*math.pi*25**3/3 if sphere else 42**3
    path = folder/"model.inp"
    text = re.sub(r"(?m)^(\s*rate = )\S+",r"\g<1>0",path.read_text())
    text = re.sub(r"offRatekb = \S+","offRatekb = 0",text)
    assert text.count("offRatekb = 0") == 2 and "trajWrite = 2" in text
    lines = [line.strip() for line in text.splitlines() if "->" in line]
    source_count = len(mix.sources) if several else int(mix.source is not None)
    assert len(lines) == 2+len(mix.sinks)+source_count+int(mix.mode == "state")
    path.write_text(text)
    for name,(on,off,mean,loss,switch) in zip(edits,rates):
        file = ["start reactions"]
        for line in reversed(lines):
            file.append(line)
            if "<->" in line:
                file.extend([f"onRate3Dka = {on}",f"offRatekb = {off}"])
            else:
                if line.startswith("0 ->"):
                    if several:
                        kind = "ABC".index(line.split("-> ")[1][0])
                        assert kind in mix.sources
                        value = mix.mean(kind,mean)/(0.6022*volume*3e-7)
                    else:
                        value = mean/(0.6022*volume*3e-7)
                elif line.endswith("-> 0"):
                    kind = "ABC".index(line[0])
                    assert kind in mix.sinks
                    # 9ka writes the primary loss verbatim, including integer zero.
                    # 9kd and its successors always divide, even for the first sink.
                    index = mix.sinks.index(kind)
                    value = loss if not several and index == 0 else loss/2**index
                else:
                    value = switch
                file.append(f"rate = {value}")
        (folder/(name+".inp")).write_text("\n".join(file+["end reactions",""]))
    return mix,labels


def start(labels):
    initial = {v: int(v != "changed") for v in set(labels.values())-{"bound"}}
    return ((dict.fromkeys(range(3),0),set(),3,0,initial),0,"")


def verify_state(mix,record):
    states,bound,allocated,edges,counters = record
    assert len(bound) <= 2*edges
    if mix.mode == "state":
        assert states[mix.kind] == 0
        assert all(value == 1 for i,value in states.items() if i >= 3)
        assert counters["changed"] == states.get(mix.sink,1)
    if several:
        assert allocated <= len(mix.issued)
        counts = [sum(mix.issued[i]==k for i in states) for k in range(3)]
        for kind,label in mix.creation.items():
            assert counters[label] == mix.issued[:allocated].count(kind)
        for label,value in mix.expected(counts,allocated).items():
            assert counters[label] == value
        return
    if mix.source is None:
        assert allocated == 3
    else:
        assert counters["added"] == allocated-2
    retired = set(range(allocated))-states.keys()
    first, other = mix.losses(retired)
    if mix.shared:
        assert counters["lost"] == 1-first-other
    else:
        assert counters["lost"] == 1-first and counters["other"] == 1-other


def compare(target,scenario,sphere,report,history,*,bound=None,parents=None):
    adding = bound is not None
    suffix = ("_bound" if bound else "_free") if adding else ""
    folder = base.root/("ABC"[target]+"_"+scenario+suffix+("_sphere" if sphere else "_box"))
    mix,labels = setup(folder,target,scenario,sphere)
    if adding:
        import domain_new_population as addition
        assert several and target == 1
        addition.split(folder, bound)
        poses = addition.parent_runs(folder, bound, parents)
    saved,outputs,writers = {},{},{}
    issued = {None:[0,1,2]}
    for tag,grid,workers,first,last,parent,length,ref in runs:
        source, changes = parent, edits[:length]
        if adding:
            changes = addition.prefix + changes
            if parent is None:
                first = 1
                source = "fixed" if tag == "one" else "prior"
            if tag == "direct":
                source = "fixed"
        dest,n = base.run(folder, first, last, tag, grid, workers, source, changes,
                          hierarchical=tag in ("staged","cold","final_many"))
        trace = {first:saved[parent][first] if parent else start(labels)}
        if adding and parent is None and bound:
            initial,_,_ = trace[first]
            trace[first] = ((initial[0], {0,1}, 3, 1, initial[4]), 0, "")
        if several:
            mix.issued = issued[parent][:trace[first][0][2]]
        updated = rates[length-1][2:4] if length else (0,0)
        merged,frames = base.physical(mix.mode,labels,dest,n,first,last,trace,history,
                                     rates=updated,prior=writers.values(),width=mix.width,mixture=mix)
        if adding and first == 1:
            addition.verify_placement(merged,poses)
        if several:
            issued[tag] = mix.issued.copy()
            if ref:
                assert issued[tag] == issued[ref]
        if ref:
            assert merged == outputs[ref],(folder,tag,ref)
            assert all(trace[t] == saved[ref][t] for t in range(min(first+1,last),last+1))
        if tag == "tail":
            assert trace == {t:saved["final"][t] for t in (9,10)}
            assert merged["cif"] == outputs["final"]["cif"]
        if first == last:
            assert not merged["changes"]
        for t in range(min(first+1,last),last+1):
            manifest = (dest/f"restart-{t}/manifest").read_text().splitlines()[0].split()
            writer,step,seed,allocated,ranks,prior,live = map(int,manifest[1:])
            assert writers.setdefault(length,writer) == writer and len(set(writers.values())) == len(writers)
            record,kept,_ = trace[t]
            verify_state(mix,record)
            if t > first or not kept:
                assert writer == prior
            if length < 2:
                assert allocated == live == 3
            if length == 3 and t > first:
                assert allocated == trace[first][0][2]
            if length == 4 and t > first:
                assert trace[t-1][0][0].keys() <= record[0].keys()
        saved[tag],outputs[tag] = trace,merged
        report.writerow([folder.name,tag,n,workers,first,last,length,ref or "-",writer,prior,allocated,live,kept,
                         *(base.digest(merged[k]) for k in base.outputs)])


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    with (base.root/"combined.tsv").open("w") as out, (base.root/"combined_components.tsv").open("w") as detail:
        report = csv.writer(out,delimiter="\t",lineterminator="\n")
        history = csv.writer(detail,delimiter="\t",lineterminator="\n")
        report.writerow("case run ranks threads start end prefix reference writer history allocated live retained".split()
                        + list(base.outputs))
        history.writerow("case run step writer allocated live created removed bonds bound active retained components".split())
        if os.getenv("ADDED_SOURCES") == "1":
            with (base.root/"parents.tsv").open("w") as record:
                parents = csv.writer(record,delimiter="\t",lineterminator="\n")
                parents.writerow("case run ranks threads start end version writer bonds".split() + list(base.outputs))
                for sphere in (False, True):
                    for bound in (False, True):
                        for scenario in scenarios:
                            compare(1,scenario,sphere,report,history,bound=bound,parents=parents)
                            record.flush()
                            out.flush()
                            detail.flush()
            print(4*len(scenarios)*(3+len(runs)),"fixed-to-changing segments verified")
            raise SystemExit(0)
        for sphere in (False,True):
            for target in range(3):
                for scenario in scenarios:
                    compare(target,scenario,sphere,report,history)
                    out.flush()
                    detail.flush()
    print(6*len(scenarios)*len(runs),"multi-source segments verified" if several else "multi-sink segments verified")
