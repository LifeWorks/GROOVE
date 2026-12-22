"""Verify the turnover and spherical transport evidence, optionally reading Kodiak jobs."""
from collections import Counter
from itertools import product
from pathlib import Path
import sys

from measure import collect, digest, jobs, rings, table


here = Path(__file__).resolve().parent


def turnover():
    for line in (here/"tables.sha256").read_text().splitlines():
        expected,name = line.split()
        assert digest(here/name)==expected
    baseline = {}
    keys = [("-".join(x),str(step))
            for x in product(("box","sphere"),("1","4"),("rapid","mixed","held"),("123","61","17","23"))
            for step in (1,4,7)]
    for job,scores in [(317661,[0,70,8,10]),(317663,[17,72,62,64]),
                       (317666,[21,72,66,69]),(317670,[24,72,72,71])]:
        rows = table(here/f"{job}.tsv")
        assert [(r["case"],r["step"]) for r in rows]==keys
        for shape,totals in [("box",[724,595,488,595]),("sphere",[714,571,478,1285])]:
            grid = [r for r in rows if r["case"].startswith(shape)]
            assert [sum(int(r[k]) for r in grid[::3]) for k in
                    ("captures","releases","rebindings","cpp_events")]==totals
            strict = [sum(r["xyz"]=="-" for r in grid[::3])]
            strict += [sum(r[k]=="-" for r in grid) for k in ("own","incoming","returned")]
            assert strict==([23,72,69,72] if shape=="box" else scores)
            for r in grid:
                assert int(r["captures"])>int(r["rebindings"])>0
                assert int(r["cpp_events"])==int(r["releases"])+(shape=="sphere")*int(r["captures"])
                if job==317661:
                    baseline[r["case"]]=r["final"]
                if job==317670:
                    assert r["old_final"]==baseline[r["case"]]
                    if shape=="sphere":
                        assert all(float(r[k])==0 for k in ("error","dummy","own_error","own_dummy",
                                   "in_error","in_dummy","compared_error"))
                        assert r["compared"]=="-" and r["returned"]==r["cpp_self"]
                    else:
                        assert r["layout"]=="10" and r["cpp_self"]=="-"
                        assert r["compared"]==r["incoming"]==r["xyz"]
            if job==317670 and shape=="sphere":
                assert Counter(r["layout"] for r in grid)=={"41":46,"42":26}
                assert [(r["case"],r["step"],r["cpp_self"]) for r in grid if r["cpp_self"]!="-"]==[
                    ("sphere-4-mixed-123","4","9")]
                assert 3.25e-8<max(float(r["out_error"]) for r in grid)<3.27e-8
            if shape=="box":
                assert [r["case"] for r in grid[::3] if r["xyz"]!="-"]==["box-1-held-123"]
                assert max(float(r["error"]) for r in grid)<5e-8
    print("48 histories, 1438 captures, 1166 releases, 966 repeat captures, 144 cuts per layout")


def clusters():
    geo = table(here/"geometry.tsv")
    names = ("threshold","rings")
    a,b = [[r for n in names for r in table(here/(n+suffix+".tsv"))] for suffix in ("","-reflected")]
    assert len(a)==len(b)==len(geo)==75
    def scores(rows):
        return [sum(r[k]=="-" for r in rows) for k in ("count","xyz","rng")]
    assert scores(a)==[55,1,54] and scores(b)==[55,55,55]
    clean = []
    for x,y,g in zip(a,b,geo):
        assert list(x.values())[:15]==list(y.values())[:15]
        assert "-".join(list(x.values())[:5])==g["case"]
        for policy in ("serial","physical"):
            assert float(g[policy+"_radius"])<=70+1e-8
            assert float(g[policy+"_min"])>=1-1e-8
        if y["count"]=="-":
            assert y["rng"]==y["xyz"]=="-" and x["count"]=="-"
            assert y["cpp"]==y["falls"]
            assert float(g["reflected_delta"])<1.1e-19 and float(g["import_delta"])==0.
            clean.append(int(y["falls"]))
        else:
            assert float(g["stock_min"])<1
    assert (len(clean),sum(n>0 for n in clean),sum(clean))==(55,34,284)
    print("75 rings, all 55 admissible controls match the independently reflected serial reference")


def raw(root):
    for j in jobs:
        contents = collect(root,j)
        if j==317669:
            lines = (here/"317670.tsv").read_bytes().splitlines()
            assert contents.splitlines()==[b"\t".join(line.split(b"\t")[:19]) for line in lines]
        else:
            assert contents==(here/f"{j}.tsv").read_bytes()
    assert rings(root)==(here/"geometry.tsv").read_bytes()
    for j,name in [(317680,"rings"),(317681,"rings-reflected"),
                   (317682,"threshold"),(317683,"threshold-reflected")]:
        assert digest(root/f"{j}.bcm11/surface_cluster.tsv")==digest(here/(name+".tsv"))
    source = root/"317670.bcm11/sphere-1-mixed-123"
    fixture = here.parents[1]/"tests/fixtures/surface_add"
    for name,original in [("mixed.txt","start.txt"),("mixed3.bin","RESTARTS/restart3.dat"),
                          ("mixed3-mt.bin","RESTARTS/rng_state3")]:
        assert digest(source/original)==digest(fixture/name)
    lines = [s.split("#")[0].rstrip() for s in (source/"model.inp").read_text().splitlines()]
    assert (fixture/"mixed.inp").read_text().splitlines()==[s for s in lines if s]


if __name__=="__main__":
    turnover()
    clusters()
    if len(sys.argv)>1:
        raw(Path(sys.argv[1]))
