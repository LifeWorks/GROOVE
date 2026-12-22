"""Check reflection arithmetic against each cut before and after the change."""
from pathlib import Path
import sys

from measure import baseline, collect, digest, here, jobs, table


def check():
    expected = table(baseline/"cuts.tsv")
    final = {}
    for grid in ("small","turnover","placement"):
        for r in table(baseline/(grid+".tsv")):
            final[grid,"-".join(list(r.values())[:4])] = r["final"]
    assert len(final)==272
    path = here/"offset.tsv"
    assert (here/"tables.sha256").read_text()==digest(path)+"  offset.tsv\n"
    rows = table(path)
    assert len(rows)==len(expected)==314
    result = {}
    fields = list(expected[0])[5:-1]
    assert fields==("error carrier own own_carrier old old_carrier back "
                    "back_carrier self self_carrier cross cross_carrier").split()
    for prior,r in zip(expected,rows):
        assert list(r)==[*prior,"final"]
        assert list(r.values())[:5]==list(prior.values())[:5]
        assert len(bytes.fromhex(r["sha"]))==len(bytes.fromhex(r["final"]))==32
        assert result.setdefault((r["grid"],r["case"]),r["final"])==r["final"]
        assert all(0<=float(r[k])<=float(prior[k]) for k in fields)
    assert result.keys()==final.keys()
    assert sum(result[key]!=v for key,v in final.items())==51
    assert sum(r["sha"]!=p["sha"] for r,p in zip(rows,expected))==68
    for k,changed,nonzero,limit in [("error",66,202,1.13e-14),("old",68,17,1.13e-14),
                                    ("back",12,174,3.56e-15),("cross",68,33,1.13e-14)]:
        assert sum(r[k]!=p[k] for r,p in zip(rows,expected))==changed
        assert sum(float(r[k])>0 for r in rows)==nonzero
        assert max(float(r[k]) for r in rows)<limit
    for k in set(fields)-{"error","old","back","cross"}:
        assert all(r[k]==p[k] for r,p in zip(rows,expected))
    print("272 histories, 314 cuts, 68 changed checkpoints and 51 changed final files")
    print("No larger error on any cut, maximum separation below 1.13e-14 nm")


if __name__=="__main__":
    check()
    if len(sys.argv)>1:
        for name,args in jobs.items():
            assert collect(Path(sys.argv[1]),*args)==(here/(name+".tsv")).read_bytes()
