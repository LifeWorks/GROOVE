"""Reconstruct occupancy, serial motion and both forms of carrier mobility from Kodiak."""
import csv
from io import StringIO
from itertools import product
from math import hypot
from pathlib import Path
from runpy import run_path
import sys

here = Path(__file__).resolve().parent
prior = run_path(str(here.parent/"9er/measure.py"))
digest,table,compare = (prior[k] for k in ("digest","table","compare"))
revisions = {
    317733:"e46a969c3187525c1a5a4759ce81b7a96321ca1e",
    317734:"a0aa4b76976ac113194106d3a480131ef50f71bf",
    317736:"7d68241070253b6a2e13fcc287c803d0e71896b3",
    317738:"5c771d155b224b9d8d65d4ac8093b639d0ca121b",
    317739:"0bb172afa207fc3e4b2e0e57ca0eaacf42d7aff4",
    317741:"05d819e4937c8cd8803c57435c032d56c3e2cf4a",
    317749:"8d76a3288cb99e68210e8b0a70651015cbd2ad2d",
    317752:"2de51f1d48314fb8b33fc80238c22109a2266423",
    317756:"91be6c1e4b616defd3219f719cebcd743f43df7e",
    317759:"380463a10f2b5c5348cba0f0b8d756c056c31b1d",
}
runs = {"small":[317733,317734,317736,317738,317739,317754,317758,317761],
        "turnover":[317742,317749,317753,317756,317759],
        "placement":[317741,317750,317752,317757,317760]}


def cases(name):
    shapes = ("box","sphere")
    if name=="placement":
        return list(product(shapes,("1",),("held",),map(str,range(1,65))))
    return list(product(shapes,("1","2","4"),("rapid","mixed","held"),("123","61","17","23")))


def column(path):
    lines = path.read_text().split("#All Complexes")[1].splitlines()
    return list(map(float,lines[6].split()))


def inspect(d,row,single=False):
    copies = 16 if single else 4
    shape = row["shape"]
    capacity = int(row["sites"])
    def read(folder,at=0,foreign=False):
        data = prior["read"](folder,shape,copies,at,foreign,capacity=capacity,single=single)
        for pose in data[5].values():
            if shape=="sphere":
                assert all(hypot(*p)<=5+1e-8 for p in pose[2:])
            else:
                assert all(abs(v)<=h+1e-8 for p in pose[2:] for v,h in zip(p,(6,6,12)))
        return data
    held = d/"full"
    data = read(held)
    original = read(d,0,True)
    assert prior["occupancy"](data,copies,single=single)==tuple(int(row[k]) for k in ("captures","releases","rebindings"))
    assert digest(held/"restart.rsdat")==row["final"]
    values = [int(r[0]) for r in data[1].values()]
    assert all(0<=k<=capacity for k in values)
    assert row["free"]==row["original"]==",".join(map(str,values))
    omit = shape=="box"
    direct = compare(data,original,omit)
    assert direct[0]=="-"
    at = min(range(1,10),key=values.__getitem__)
    cuts = [at]
    later = [i for i in range(at+1,10) if values[i]>values[at]]
    if later:
        cuts.append(later[0])
    entries = table(d/"cuts.tsv")
    assert [int(r["step"]) for r in entries]==cuts
    for i,entry in zip(cuts,entries):
        native = d/f"native{i}"
        saved = d/f"cut{i}"
        assert digest(native/"restart.rsdat")==row["final"]
        assert digest(saved/"restart.rsdat")==entry["sha"]
        assert (saved/"restart.rsdat").read_text().split()[1]==entry["layout"]
        assert entry["free"]==str(values[i])
        assert column(d/f"RESTARTS/restart{i}.dat")==column(saved/"restart.dat")==[.03,.03,0.]
        imports = []
        for label in ("native","own","old"):
            result = compare(data,read(d/f"{label}{i}",i))
            assert result[0]=="-"
            if label=="native":
                assert result==("-",0.,0.)
            else:
                imports.extend(result[1:])
        for label,a,b in [("back",saved/"restart.dat",saved/"rng_state"),
                          ("self",d/f"RESTARTS/restart{i}.dat",d/f"RESTARTS/rng_state{i}")]:
            assert digest(a)==digest(d/f"{label}{i}/restart.dat")
            assert digest(b)==digest(d/f"{label}{i}/rng_state")
        back = read(d/f"back{i}",i,True)
        control = read(d/f"self{i}",i,True)
        returned = compare(data,back,omit)
        own = compare(original,control)
        cross = compare(control,back)
        assert returned[0]==own[0]==cross[0]=="-"
        assert all(entry[k]=="-" for k in ("native","own","old","returned","self","cross"))
        yield [d.name,i,values[i],entry["layout"],*direct[1:],*imports,*returned[1:],*own[1:],*cross[1:],entry["sha"]]


def collect(root):
    history,evidence = StringIO(),StringIO()
    hw = csv.writer(history,delimiter="\t",lineterminator="\n")
    ew = csv.writer(evidence,delimiter="\t",lineterminator="\n")
    hw.writerow("grid job revision exact count xyz rng exit sha".split())
    ew.writerow(("grid case step free layout error carrier own own_carrier old old_carrier back back_carrier "
                 "self self_carrier cross cross_carrier sha").split())
    for name,ids in runs.items():
        keys = cases(name)
        for n in ids:
            revision = revisions[max(j for j in revisions if j<=n)]
            run = root/f"{n}.bcm11"
            log = (run/"job.log").read_text().splitlines()
            assert log[0]=="Testing "+revision
            assert digest(run/"cpp")=="cd8c5542146856514bd64d279b74ceb2fddbfb363d1f6f29778774cbfbd9fad4"
            path = run/"surface_capacity.tsv"
            rows = table(path)
            assert [tuple(list(r.values())[:4]) for r in rows]==keys
            fields = ["count","xyz","rng"]
            exact = sum(all(r[k]=="-" for k in fields) for r in rows)
            assert log[-1]==f"exit={int(exact!=len(rows))}"
            if exact!=len(rows):
                assert log[-2]==f"AssertionError: {exact}"
            if n==ids[-2]:
                # The original carrier-mobility check stopped every import.
                assert all(r["count"]=="failed" for r in rows)
                for key in keys:
                    d = run/"-".join(key)
                    old, = d.glob("old*.log")
                    assert "invalid carrier component" in old.read_text()
                    i = int(old.stem[3:])
                    assert column(d/f"RESTARTS/restart{i}.dat")==[.03,.03,0.]
                    assert column(d/f"cut{i}/restart.dat")==[.025,.025,0.]
            else:
                assert all(r["count"]!="failed" for r in rows)
            hw.writerow([name,n,revision,exact,*[sum(r[k]=="-" for r in rows) for k in fields],
                         log[-1][-1],digest(path)])
        assert digest(root/f"{ids[-3]}.bcm11"/"surface_capacity.tsv")==digest(path)
        for key,row in zip(keys,rows):
            d = run/"-".join(key)
            try:
                for cut in inspect(d,row):
                    ew.writerow([name,*cut])
            except AssertionError as error:
                raise AssertionError(d) from error
        print(name,n,len(keys),"verified histories",flush=True)
        yield name,path.read_bytes()
    yield "history",history.getvalue().encode()
    yield "cuts",evidence.getvalue().encode()


if __name__=="__main__":
    for name,data in collect(Path(sys.argv[1])):
        (Path(sys.argv[2])/(name+".tsv")).write_bytes(data)
