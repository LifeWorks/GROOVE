"""Isolate the effects of the release law and the stored component center."""
from collections import Counter
from pathlib import Path
import sys

from measure import digest, gather, grid, here, jobs, names, table


def check():
    manifest = (here/"tables.sha256").read_text().splitlines()
    assert len(manifest)==5
    for line in manifest:
        expected,name = line.split()
        assert digest(here/name)==expected
    cuts = table(here/"cycles.tsv")
    assert len(cuts)==144
    for r in cuts:
        assert all(r[k]=="-" for k in ("xyz","own","incoming","returned","cpp_self","compared"))
        assert all(float(v)==0 for k,v in r.items() if k.endswith(("error","dummy")))
    print("48 direct histories, 144 returns and 144 C++ self restarts match at full recorded precision")
    expected = [("-".join(case),str(i),name) for case in grid for i,name in enumerate(names[case[2]],1)]
    control = table(here/"both.tsv")
    assert len(control)==192
    assert Counter(r["version"] for r in control)=={"41":161,"42":31}
    assert sum(int(r["start"]) for r in control[::3])==532
    assert [sum(int(r[k]) for r in control) for k in ("captures","breaks","repeats")]==[1299,1524,1213]
    assert sum(int(r["breaks"]) for r in control if r["profile"]=="drain")==133
    for i,r in enumerate(control):
        start,end = map(int,(r["start"],r["end"]))
        assert end==start+int(r["captures"])-int(r["breaks"])
        assert 0<=int(r["repeats"])<=int(r["captures"])
        if i%3:
            assert r["start"]==control[i-1]["end"]
        if r["profile"]=="park":
            assert r["captures"]==r["breaks"]=="0" and start>0
        if r["profile"]=="drain":
            assert end==0 and r["captures"]=="0" and start>0
        assert len(bytes.fromhex(r["final"]))==32
    for name,score in zip(jobs,[46,62,48,64]):
        rows = table(here/(name+".tsv"))
        assert [(r["case"],r["phase"],r["profile"]) for r in rows]==expected
        release = name in ("release","both")
        center = name in ("center","both")
        failed = set()
        for r,want in zip(rows,control):
            assert all(r[k]==want[k] for k in [*list(want)[:9],"final"])
            case,phase = r["case"],r["phase"]
            stuck = not release and r["profile"]=="drain"
            skip = not release and "-drain-" in case and phase=="3"
            assert int(r["imported"])==1-int(skip)
            assert r["count"]==r["rng"]==("5" if stuck else "-")
            xyz = "5" if stuck else "-"
            old = "-"
            if not center and case=="sphere-1-rapid-61":
                if phase=="2":
                    xyz = "7"
                if phase=="3":
                    old = "7"
            if not center and case=="sphere-4-rapid-17" and phase=="3":
                old = "9"
            assert r["xyz"]==xyz and r["old_xyz"]==old
            if stuck:
                assert r["error"]==r["dummy"]=="-"
            if center:
                assert all(float(r[k])==0 for k in ("old_error","old_dummy"))
                if not stuck:
                    assert r["error"]==r["dummy"]=="0.0"
            if xyz!="-" or old!="-" or skip:
                failed.add(case)
        if not center:
            assert sum(r["error"]!="-" and float(r["error"])>0 for r in rows)==12
            assert sum(float(r["old_error"])>0 for r in rows)==7
            assert 5.86e-6<max(float(r["old_error"]) for r in rows)<5.87e-6
        assert len(grid)-len(failed)==score
        print(jobs[name],name,score,"of",len(grid),"histories,",sum(int(r["imported"]) for r in rows),"old imports")


if __name__=="__main__":
    check()
    if len(sys.argv)>1:
        root = Path(sys.argv[1])
        for name,data in gather(root):
            assert data==(here/(name+".tsv")).read_bytes()
        fixture = here.parents[1]/"tests/fixtures/surface_add"
        source = root/"317716.bcm11/box-1-drain-123/back1/RESTARTS"
        for path,file in [("restart4.dat","park4.bin"),("rng_state4","park4-mt.bin")]:
            assert digest(source/path)==digest(fixture/file)
