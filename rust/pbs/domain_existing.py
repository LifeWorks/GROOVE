"""Reversible trimer interactions added to a fixed set of distributed partners."""
import csv
from itertools import product
import os
import shutil

from domain_assemblies import root, run, validate, metrics, groups, digest
from rigid_existing import setup, profiles, orders, late_ab

fields = ("domains","changes","counts","histogram","cif","transitions","complexes")


def runs(cut):
    return [
        ("one","1x1x1",1,0,cut,None,0,None),
        ("four","2x2x1",1,0,cut,None,0,"one"),
        ("first","1x1x2",2,cut,cut,"four",1,None),
        ("second","1x3x1",1,cut,cut,"first",2,None),
        ("held","1x1x1",1,cut,3,"one",2,None),
        ("split","2x2x1",1,cut,3,"second",2,"held"),
        ("off","2x1x1",2,3,3,"split",3,None),
        ("free","1x1x1",1,3,6,"held",3,None),
        ("held_many","1x3x1",1,3,6,"off",3,"free"),
        ("on","1x1x2",2,6,6,"held_many",4,None),
        ("last","1x1x1",1,6,10,"free",4,None),
        ("advanced","2x1x2",1,6,10,"on",4,"last"),
        ("tail","1x3x1",1,8,10,"advanced",4,None),
    ]


def trial(key,out):
    shape, profile, order, cut = key
    folder = root/"-".join(map(str,key))
    edits = setup(folder,shape,profile,order,True)
    stages = [[],edits[:1],edits,edits+["disable"],edits+["disable","enable"]]
    saved = {}
    for tag,grid,workers,start,end,parent,prefix,ref in runs(cut):
        dest,n = run(folder,start,end,tag,grid,workers,parent,stages[prefix],hierarchical=tag=="advanced")
        totals = metrics(dest,n,start,end,3)
        merged = validate(dest,n,start,end,"ABC")
        merged["complexes"] = [f"{t}\t{item}" for t in range(start+1,end+1)
                               if t % 2 == 0 or t == end for item in groups(dest,n,t)]
        trace = []
        for t in range(start,end+1):
            poses = [s.split("\t") for s in merged["domains"] if s.startswith(str(t)+"\t")]
            assert [r[1] for r in poses] == [r[2] for r in poses] == ["0","1","2"]
            bonds = sum(s.split(",")[4] != "-" for r in poses for s in r[-1].split("|"))
            assert bonds % 2 == 0
            trace.append(bonds//2)
        assert max(trace) == totals[-1]
        if parent:
            assert merged["domains"][:3] == [r for r in saved[parent]["domains"] if r.startswith(str(start)+"\t")]
        if ref:
            for k in fields:
                assert merged[k] == saved[ref][k], (key,tag,k)
        if tag == "tail":
            assert merged["domains"] == saved["last"]["domains"][6:]
            assert merged["counts"][1:] == saved["last"]["counts"][3:]
            assert merged["cif"] == saved["last"]["cif"]
            assert merged["transitions"] == saved["last"]["transitions"][2:]
        if tag in ("free","held_many"):
            assert trace[-1] == 0 and totals[1] == 0 and totals[3] == trace[0]
        if start == end:
            assert not merged["changes"] and totals[:7] == [0]*7
        if late_ab and tag in ("held","split") and cut == 0:
            # Follow the actual a1-b2 link across the seam, independent
            # of the order of products in the copy-number table.
            codes = [r.split("\t")[-1].split("|")[0].split(",")[4:]
                     for r in merged["domains"] if r.split("\t")[1] == "0"]
            assert codes[0][0] == "-" and codes[1:] == [["1","1"]]*3, (key, codes)
            assert trace == [0,1,1,1]
        if tag == "held" and cut == 0:
            # Compare to the same products declared from the outset.
            original = folder/"model.inp"
            contents = original.read_bytes()
            try:
                shutil.copyfile(folder/"complete.inp", original)
                fresh,_ = run(folder,0,3,"fresh","1x1x1",1)
                expected = validate(fresh,1,0,3,"ABC")
                for k in fields[:-1]:
                    assert merged[k] == expected[k], (key,"fresh",k)
            finally:
                original.write_bytes(contents)
        saved[tag] = merged
        out.writerow([*key,tag,n,workers,start,end,"+".join(stages[prefix]) or "-",
                      *totals,"".join(map(str,trace)),*(digest(merged[k]) for k in fields)])
    print(*key,"ok")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    shape = os.environ["BODY_VOLUME"]
    assert shape in ("box","sphere")
    with (root/"segments.tsv").open("w") as f:
        out = csv.writer(f,delimiter="\t",lineterminator="\n")
        out.writerow(("shape profile order cut part ranks threads start end edits regions associations cross releases "
                      "migrated migrated_linked replays rounds bytes bonds trace").split()+list(fields))
        for key in product((shape,),profiles,orders,(0,1)):
            trial(key,out)
            f.flush()
