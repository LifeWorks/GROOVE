"""Cross-check the seven serial cuts and five marked writers from Git."""
from itertools import product
from pathlib import Path
import runpy

old = runpy.run_path(str(Path(__file__).resolve().parent.parent/"9vs/check.py"))
cuts = dict(source=(0,4), first=(0,4), both=(0,4), active=(4,6),
            pause=(4,6), recovery=(6,10), again=(10,11))
teams = dict(native=(1,1), auto=(4,1), explicit=(2,2), legacy=(2,1))
fields = "positions counts labels serial max_p by_a by_c by_d recovered".split()


def verify(stage, name):
    original = old["segments"]("9vv",name)
    rows = old["data"](stage+"/"+name)
    by = {(r["seed"],r["reversible"],r["free_first"],r["stage"]):r for r in rows}
    assert len(by) == len(rows) == 368
    frames = 0
    for key in product(("1","7","19","123"),"01","01"):
        serial = original[key+("tail",)]["serial"]
        for cut, (start,end) in cuts.items():
            ref = by[key+(cut+"-native",)]
            assert serial == ref["serial"]
            for method, team in teams.items():
                if method == "legacy" and cut not in ("source","first"):
                    continue
                current = by[key+(cut+"-"+method,)]
                assert (int(current["start"]),int(current["end"])) == (start,end)
                assert (int(current["ranks"]),int(current["threads"])) == team
                assert all(current[k] == ref[k] for k in fields), (key,cut,method)
                frames += end-start+1
    assert frames == 1504
    print(stage,name,len(by),"segments,",frames,"frames")
    return by


if __name__ == "__main__":
    for geometry in ("bulk","plane"):
        verify("9vz",geometry)
