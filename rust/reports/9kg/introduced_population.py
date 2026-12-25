"""Audit early fixed and mixed cuts and replay the addition from each writer."""
import csv
from io import StringIO
from pathlib import Path
import struct

from domain_assembly_turnover_rates import base, edits, rates
from domain_many_sinks import start
from domain_new_population import parents, prefix, split

here = Path(__file__).resolve().parent
cuts = (("parallel",1,4), ("prior",1,2), ("four",1,4))
records = base.table(here/"parents.tsv")
assert len(records) == 72


def verify(saved,folder,name,mix,labels,runs,pieces,replay,members):
    bound = "_bound_" in name
    fixed = {r["run"]:r for r in records if r["case"] == name}
    assert len(fixed) == 3
    for tag,grid,workers,t,_ in parents:
        row = fixed[tag]
        ranks = int(grid[0])*int(grid[2])*int(grid[4])
        assert [int(row[k]) for k in ("ranks","threads","start","end","version","bonds")] == [
            ranks,workers,t,1,3 if t else 1,int(bound)]
    assert all(fixed["parallel"][k] == fixed["fixed"][k] for k in ("writer",*base.outputs))
    assert len({fixed["fixed"]["writer"],fixed["prior"]["writer"],runs["one"]["writer"]}) == 3
    initial = start(labels)[0]
    state = (initial[0], {0,1} if bound else set(), 3, int(bound), initial[4])
    for tag,step,ranks in cuts:
        directory = folder/tag/"restart-1"
        directory.mkdir(parents=True)
        for path in members(tag,step,ranks):
            (folder/path).write_bytes(saved.read(name+"/"+path))
        meta = (directory/"manifest").read_text().splitlines()
        version = {"parallel":1,"prior":3,"four":4}[tag]
        writer = int((runs if tag == "four" else fixed)[tag]["writer"])
        allocated = 3 if tag == "four" else 2
        header = meta[0].split()
        assert header[0] == "NRAM"+str(version) and len(meta) == ranks+1
        assert list(map(int,header[1:6])) == [writer,step,123,allocated,ranks]
        for rank in range(ranks):
            data = (directory/f"rank-{rank}.bin").read_bytes()
            assert data[:5] == b"NRAS"+bytes([version])
            assert struct.unpack_from("<6Q",data,5) == (writer,step,123,allocated,rank,ranks)
            if version >= 3:
                assert struct.unpack_from("<Q",data,53)[0] == int(header[6])
        if tag == "four":
            key,states,occupied,totals,kept,checksum = base.inspect(
                folder/tag,step,ranks,mix.width,labels,3,{0,1,2},int(bound),mixture=mix)
            assert key == writer and (states,occupied,3,int(bound),totals) == state
            assert (kept,checksum) == (int(pieces[tag,step]["retained"]),pieces[tag,step]["components"])
        if not replay:
            continue
        for layout,workers in (("1x1x1",1), ("1x2x1",2), ("2x1x2",1)):
            for ref,stop,length in (("one",1,0),("direct",5,2)):
                job = tag+"_"+layout+"_"+ref
                out,n = base.run(folder,1,stop,job,layout,workers,tag,prefix+edits[:length],hierarchical=True)
                mix.issued = [0,1,2]
                trace = {1:(state,0,"")}
                change = rates[1][2:4] if length else (0,0)
                merged,_ = base.physical(mix.mode,labels,out,n,1,stop,trace,csv.writer(StringIO()),
                                         rates=change,prior=(),width=mix.width,mixture=mix)
                assert all(base.digest(merged[k]) == runs[ref][k] for k in base.outputs)
                for t in range(min(2,stop),stop+1):
                    assert trace[t][-1] == pieces[ref,t]["components"]
    mix.issued = [0,1,2]
