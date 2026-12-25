"""Recompute the 120 serial verdicts and optionally inspect the four archived histories."""
import csv
from itertools import product
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
from zipfile import ZipFile

here = Path(__file__).resolve().parent
fields = ("xyz","counts","pairs","changes","rng")
seeds = ("1","17","123","832",*map(str,range(2,17)),"18")


def read(name):
    with (here/name).open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


def tables():
    before, after = read("before.tsv"), read("joins.tsv")
    assert len(before) == len(after) == 120
    keys = list(product(("sphere","box"),"012",seeds))
    divergent = {("box","0","2"):"6", ("box","2","2"):"7", ("box","2","5"):"9"}
    for key, old, new in zip(keys,before,after):
        for row in (old,new):
            assert tuple(row[k] for k in ("volume","target","seed")) == key
            assert row["set"] == ("original" if key[2] in seeds[:4] else "new")
            assert int(row["joined"]) - int(row["released"]) in range(3)
        assert all(new[k] == "-" for k in fields)
        if key in divergent:
            assert all(old[k] == divergent[key] for k in fields)
            assert int(old["span"]) > 0
        else:
            assert new == old
    seven = read("seven.tsv")
    assert len(seven) == 2 and seven[0]["run"] == "seven_default" and seven[1]["run"] == "seven_serial"
    assert seven[0]["rs_span"] == "2" and seven[0]["rs_joined"] == "0"
    assert seven[1]["rs_joined"] == seven[1]["cpp_joined"] == "1"
    assert all(seven[0][k] == "1" and seven[1][k] == "-" for k in fields)
    for build, base in (("standard","box"),("diagnostic","diagnostic")):
        assert (here/(build+"_cuts.tsv")).read_bytes() == (here.parent/"9jk"/(build+"_cuts.tsv")).read_bytes()
        rows = read(build+".tsv")
        ref = read("../9jl/"+base+".tsv")
        assert len(ref) == len(rows) == 48
        for entry, expected in zip(rows,ref):
            assert all(entry[k] == v for k,v in expected.items() if not k.startswith("to_cpp"))
        assert sum(r["to_cpp"+k]=="1" for r in rows for k in "26") == (50 if build=="standard" else 51)
    print("volume\tcohort\tstarts\tbefore\tafter\tjoined\treleased\tbonded\tsystem\tspan")
    for volume, cohort in product(("sphere","box"),("original","new")):
        pairs = [(a,b) for a,b in zip(before,after) if b["volume"] == volume and b["set"] == cohort]
        print(volume,cohort,len(pairs),sum(a==b for a,b in pairs),len(pairs),
              *(sum(int(b[k]) for a,b in pairs) for k in ("joined","released","bonded","system","span")),sep="\t")


def raw():
    sys.path.insert(0,str(here.parents[1]/"pbs"))
    from mixed_join import observations, geometry
    from mixed_body_inputs import Mixture
    with TemporaryDirectory() as folder, ZipFile(here/"joins.zip") as z:
        names = {p.split("/")[0] for p in z.namelist()}
        assert names == {"sphere_0_17","sphere_1_17","seven_default","seven_serial"}
        z.extractall(folder)
        for name in sorted(names):
            d = Path(folder)/name
            head, data = observations(d/"rs", d/"rs/RESTARTS")
            control, reference = observations(d/"DATA",d/"RESTARTS")
            assert head == control
            if name.startswith("sphere"):
                k = int(name.split("_")[1])
                assert data == reference
                assert geometry(Mixture(k), True, data) == ((8,8,8) if k == 0 else (2,2,2))
            elif name == "seven_serial":
                assert data == reference
            else:
                assert data[2][1][-5] == 2 and reference[2][1][-1] == 1
                assert all(x[0] == y[0] and x[1] != y[1] for x,y in zip(data,reference))


if __name__ == "__main__":
    if not __debug__ or sys.argv[1:] not in ([], ["--archive"]):
        raise SystemExit("run without options or with --archive")
    tables()
    if sys.argv[1:]:
        raw()
