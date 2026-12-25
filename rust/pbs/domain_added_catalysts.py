"""Verify a parent's shared catalytic action across live rigid MPI additions."""
import csv
from itertools import product
import os

from added_catalysts import setup, edits, gate_state, late_switch
from domain_assemblies import digest, metrics, root, run, validate
from domain_assembly_additions import fields, inspect, runs


def model(shape, gate, mode, copies):
    folder = root/f"{shape}-{gate}-{mode}"
    setup(folder, shape, 1, gate, mode, copies, os.getenv("COMPACT_CONDITIONS") == "1")
    path = folder/"model.inp"
    text = path.read_text().replace("restartWrite = 10", "restartWrite = 1")
    text = text.replace("pdbWrite = 1000000", "pdbWrite = 1\n    assocDissocWrite = true")
    path.write_text(text)
    for name in edits:
        (folder/name).rename(folder/(name+".inp"))
    return folder


def trace(data, start, end, kinds, gate, copies, past, prefix, later):
    poses = {}
    for line in data["domains"]:
        t, i, kind, _, _, _, _, sites = line.split("\t")
        poses[int(t), int(i)] = (int(kind), [s.split(",")[3:] for s in sites.split("|")])
    header, *counts = csv.reader(data["counts"])
    labels, *obs = csv.reader(data["observables"])
    extra = ["gate", "reset"][:len(kinds)-3] if late_switch else []
    assert labels[1:] == ["bound", "changed", *extra] and len(obs) == end-max(1,start)+1
    counters = {}
    assert len(counts) == end-start+1
    partners = "CB"+kinds[3:]
    assert len(header) == 1+2+2*len(kinds)+len(partners)
    sequence = ""
    for t, row in enumerate(counts, start):
        numbers = dict(zip(header[1:], map(int, row[1:])))
        bound = dict(zip(partners, map(int, row[-len(partners):])))
        p = numbers["A(a1~P)"]
        n = sum(bound.values())
        assert p+n+numbers["A(a1~U)"] == 1
        sequence += "P" if p else next((k for k, v in bound.items() if v), ".")
        events = past + sequence[int(start == 0):]
        assert len(events) == t
        state, counts_by_label = gate_state(gate, events, prefix, later)
        assert numbers["A(a2~"+state+")"] == 1
        assert bound.get("E" if state == "U" else "D", 0) == 0
        active, aux = poses[t,0][1]
        assert aux == [str(int(state=="P")), "-", "-"] and active[0] == str(p)
        for k, edges in bound.items():
            site = "c1" if k == "C" else "b2"
            assert numbers[f"{k}({site})"] + edges == (copies if k in "DE" else 1)
            if edges:
                assert kinds[poses[t,int(active[1])][0]] == k
                assert active[2] == ("0" if k == "C" else "1")
        if n == 0:
            assert active[1:] == ["-", "-"]
        if t:
            sample = obs[t-max(1,start)]
            counters[t] = [p, *counts_by_label]
            assert list(map(int, sample[1:])) == [n, *counters[t]], (t, events, sample, counters[t])
            assert abs(float(sample[0])/3e-7-t) < 1e-6
    assert "P" not in sequence or sequence.endswith("P"*sequence.count("P"))
    return sequence, events, counters


def compare(case, out, cuts):
    shape, gate, mode = case
    copies = 2 if mode == "held" else 12
    sizes = (1,1,1,copies,copies)
    folder = model(shape, gate, mode, copies)
    name = folder.name
    writers, results, checkpoints, traces, events = {}, {}, {}, {}, {}
    for tag, grid, threads, start, end, parent, prefix, ref in runs:
        kinds = "ABCDE"[:3+min(2,max(0,prefix-1))]
        population = sum(sizes[:len(kinds)])
        late = tag in ("add_later", "again", "final", "final_many", "tail")
        introduced = (0,0,0,1,4 if late else 1)
        dest, n = run(folder, start, end, tag, grid, threads, parent, edits[:prefix],
                      hierarchical=tag in ("staged","hybrid","final_many"))
        measures = metrics(dest,n,start,end,population)
        data = validate(dest,n,start,end,kinds)
        assert len(data["domains"]) == (end-start+1)*population
        if parent:
            previous = [s for s in results[parent]["domains"] if int(s.split()[0]) == start]
            assert data["domains"][:len(previous)] == previous
        if start == end:
            assert measures[:7] == [0]*7 and not data["changes"]
        past = events[parent][:start-1] if parent else ""
        sequence, events[tag], counters = trace(data,start,end,kinds,gate,copies,past,prefix,late)
        traces[tag] = sequence
        if ref:
            expected = results[ref]
            if tag == "tail":
                assert data["domains"] == expected["domains"][-population*(end-start+1):]
                assert sequence == traces[ref][-(end-start+1):]
                assert data["changes"] == [s for s in expected["changes"] if int(s.split(",")[0][4:]) > start]
                assert data["cif"] == expected["cif"]
                assert data["transitions"] == expected["transitions"][-(end-start+1):]
                for field in ("counts","observables"):
                    assert data[field] == expected[field][:1]+expected[field][-(end-start+1):]
            else:
                assert data == expected, (name,tag,ref)
        for t in range(min(start+1,end),end+1):
            state = inspect(shape,dest,t,n,prefix,writers,introduced,sizes,
                            len(counters[t]),counters[t])
            assert state[0] == state[1] or (state[2] and t == start)
            if ref:
                assert state == checkpoints[ref,t], (name,tag,t)
            checkpoints[tag,t] = state
            cuts.writerow([name,tag,t,n,population,*state])
        results[tag] = data
        out.writerow([name, tag, n, threads, start, end, prefix, ref or "-", population, sequence,
                      *measures, *(digest(data[k]) for k in fields)])
    assert len(writers) == 5 and "P" not in traces["one"]
    if mode == "held" and traces["one"][-1] in "BC":
        assert traces["direct"][1:] == "P"*9 and traces["final"][1:] == "P"*6
    print(name, traces["direct"], traces["partial"], traces["final"], len(checkpoints), flush=True)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    with (root/"catalyst_additions.tsv").open("w") as f, (root/"catalyst_cuts.tsv").open("w") as g:
        out, cuts = (csv.writer(h, delimiter="\t", lineterminator="\n") for h in (f,g))
        out.writerow(("case run ranks threads start end prefix reference population trace regions "
                      "associations cross releases migrated migrated_linked replays rounds bytes max_bonds").split()+list(fields))
        cuts.writerow("case run step ranks population writer history retained bonds components".split())
        for case in product(("box","sphere"), "UP", ("held","free")):
            compare(case,out,cuts)
            f.flush()
            g.flush()
