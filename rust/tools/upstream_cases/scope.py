"""Compare the named 1.4 reproducers before assigning further work."""
import re
from runner import CASES, RUN, CPP, RUST, invoke

reg = RUN/"upstream/benchmarks/nerdss_optimized/regression"
cases = ["bimol_state_change","bimol_state_change_rates","sphere_no_implicit_lipid",
         "creation_placement_crowding"] + ["startup_overlap/"+k for k in (
             "file_direction","per_pair","starting_states","vicinity_gate",
             "replaced_recheck","pass_cap")]
rows = []
for folder in cases:
    name = folder.split("/")[-1]
    src = reg/folder
    files = {p.name:p.read_text() for p in src.glob("*.mol")}
    if name=="replaced_recheck":
        inp = (src/"parms.template").read_text()
        for k,v in {"BOX":30,"NP":120,"NQ":20,"SIGMA":2}.items():
            inp=inp.replace("@"+k+"@",str(v))
    else:
        inp = (src/"parms.inp").read_text().replace("@BOX@","200")
    steps=1 if folder.startswith("startup_overlap") else 3
    files["parms.inp"] = re.sub(r"(?im)^\s*nitr\s*=.*$", "    nItr = "+str(steps), inp)
    for engine,exe,mode in [("cpp",CPP,[]),("rust",RUST,["--nerdss-1.4"])]:
        label=engine+"_"+name
        try:
            out=invoke(label,exe,*mode,"-f","parms.inp","-s","20260810",inputs=files)
            restart=out/"DATA"/("restart.json" if engine=="cpp" else "restart.rsdat")
            assert restart.stat().st_size, name
            result="executed"
        except (AssertionError,OSError) as e:
            lines=(CASES/label/"run.log").read_text(errors="replace").splitlines()
            result=(lines[-1] if lines else str(e))[:320].replace("\0","?").replace("\t"," ")
        rows.append((folder,str(steps),engine,result))
        print("STATUS",*rows[-1],flush=True)
(RUN/"inventory.tsv").write_text("model\tsteps\tengine\tobservation\n"+
                                  "".join("\t".join(r)+"\n" for r in rows))
assert len(rows)==2*len(cases) and all(r[-1]=="executed" for r in rows if r[2]=="cpp")
print("Inventory complete. Rust execution alone does not establish equivalence.")
