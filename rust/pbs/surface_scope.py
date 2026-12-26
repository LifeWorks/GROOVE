"""Original clusterOverlapCheck on existing inputs rejected by the layout gate."""
import csv
from pathlib import Path
import shutil
from subprocess import TimeoutExpired
from transfer_site import root, run, cpp, rust
from explicit_rates import prepare
from plane_catalysts import setup


def configure(case):
    d=root/case
    src=Path("rust/tests/fixtures")
    if case=="contest":
        setup(d,"switch","123","syn","distinct")
        shutil.copy(src/"state_plane/contest.txt",d/"coords")
    elif case=="localized":
        prepare(d,9,"fast-memcycle")
    else:
        d.mkdir()
        model={"implicit":"implicit_lipid","sphere":"sphere","plane":"bimolecular_reversible/rev_2D"}[case]
        for p in (Path("sample_inputs/VALIDATE_SUITE")/model).glob("*.mol"):
            shutil.copy(p,d)
        shutil.copy(src/case/"cycle.txt",d/"coords")
        shutil.copy(src/case/"cycle.inp",d/"model.inp")
    path=d/"model.inp"
    text=path.read_text()
    assert "clusteroverlapcheck" not in text.lower()
    if "rngwrite" not in text.lower():
        text=text.replace("start parameters","start parameters\n    RNGwrite = 1")
    path.write_text(text.replace("start parameters","start parameters\n    clusterOverlapCheck = true"))
    return d


if __name__ == "__main__":
    args=["-f","model.inp","-s","123","-c","coords"]
    with (root/"scope.tsv").open("w",buffering=1) as f:
        table=csv.writer(f,delimiter="\t",lineterminator="\n")
        table.writerow("case solver exit row time counts".split())
        for case in ("implicit","sphere","localized","contest","plane"):
            d=configure(case)
            for solver,cmd,out in [("cpp",[cpp,*args],"DATA"),("rust",[rust,*args,"--out","rs"],"rs")]:
                try:
                    code=run(d,solver,cmd)
                except TimeoutExpired:
                    code=124
                print(case,solver,code)
                path=d/out/"copy_numbers_time.dat"
                if code or not path.exists():
                    table.writerow([case,solver,code,"-","-","-"])
                    print((d/f"{solver}.log").read_text()[-490:])
                    continue
                with path.open() as src:
                    header,*rows=csv.reader(src)
                print("rows",len(rows))
                for i,r in enumerate(rows):
                    table.writerow([case,solver,code,i,r[0],",".join(r[1:])])
                print("product count", [r[-1] for r in rows])
