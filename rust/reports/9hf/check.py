"""Verify transmission directions and the separate exact and printed-coordinate verdicts."""
from itertools import product
from pathlib import Path
import sys
import measure as m


def check(root):
    assert (m.here/"tables.sha256").read_text()=="".join(
        m.sha(p)+"  "+p.name+"\n" for p in sorted(m.here.glob("*.tsv")))
    seeds = ["1","2","7","17","123","832"]
    expected=set(product(["transfer"],"point arm rod center tip".split(),
                         "inward outward open close".split(),seeds))
    expected.update(product(["pair"],["pair1","pair2"],"retune reopen bound slow".split(),seeds))
    rows=m.read(m.here/"rates.tsv")
    for r in rows:
        key=tuple(r[s] for s in ["kind","shape","case","seed"])
        expected.remove(key)
        kind,_,case,_ = key
        assert int(r["job"])==m.jobs[kind]
        assert r["native"]==r["marked"]=="2" and r["foreign"]=="1"
        assert r["back_rng"]==r["back_counts"]=="1"
        assert r["middle"]==r["edited"]==("46" if case in ("retune","slow") else "17")
        assert int(r["cut"])==(3 if kind=="transfer" else 1)
        assert int(r["frames"])==10-int(r["cut"])==len(r["states"])-1
        if kind=="transfer":
            inward,outward=int(r["inward"]),int(r["outward"])
            if case in ("inward","close"):
                assert outward==0
            if case in ("outward","close"):
                assert inward==0
            assert int(r["states"][-1])-int(r["states"][0])==outward-inward
        if key==("pair","pair2","retune","17"):
            assert r["back_xyz"]=="0" and r["max_error_nm"]=="0.000001"
            assert r["differences"]=="10/11/x/1.327071/1.327070"
            saved,=m.read(m.here/"precision.tsv")
            assert saved["rust_snapshot"]==r["sha256"]
            x=float(saved["center_x"])+float(saved["offset_x"])
            y=float(saved["cpp_x"])
            assert x==float(saved["rust_x"]) and abs(x-y)<2.03e-10
            assert (f"{x:.6f}",f"{y:.6f}")==("1.327071","1.327070")
            if root:
                d=root/"318574.bcm11"/"pair2-retune-17"
                cpp=d/"back/RESTARTS/restart10.dat"
                assert m.sha(cpp)==saved["cpp_snapshot"]
                assert cpp.read_text().splitlines()[739].split()[0]==saved["cpp_x"]
                values=(d/"full/restart.rsdat").read_text().splitlines()[4].split()
                assert [values[i] for i in [2,11]]==[saved["center_x"],saved["offset_x"]]
        else:
            assert r["back_xyz"]=="1" and r["max_error_nm"]=="0" and r["differences"]=="-"
    assert not expected and len(rows)==168
    assert [sum(int(r[key]) for r in rows) for key in ("inward","outward","frames")]==[50,37,1272]
    if root:
        assert (m.here/"rates.tsv").read_text()==m.table(root)
    print("168 histories, 24 v46, 50 inward and 37 outward transfers, 1271/1272 exact return frames")


if __name__=="__main__":
    if not __debug__ or len(sys.argv)>2:
        raise SystemExit("check.py [PBS_ROOT]")
    check(Path(sys.argv[1]) if len(sys.argv)==2 else None)
