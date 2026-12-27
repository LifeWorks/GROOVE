"""Inventory existing digital checkpoints on both model entry paths."""
import json
import os
from pathlib import Path
from runner import RUN, CASES, RUST, invoke, identical

src = Path(os.environ["GROOVE_ARCHIVES"])
cases = [r.split("\t") for r in (src/"upstream/cases.tsv").read_text().splitlines()
         if r and not r.startswith("#")]
results = []
for name, _, filename, _, seed in cases:
    root = src/"cases"/name
    archive = root/"DATA/restart.json"
    step = str(json.loads(archive.read_bytes())["parameters"]["simItr"])
    for label, args in [
        ("direct", ["-r",archive]),
        ("dat", ["-r",src/"cases"/(name+"_norm")/"reference.dat"]),
        ("model",["--nerdss-1.4","-f",root/filename,"-m",root,"--import-cpp",archive]),
    ]:
        key = name+"_"+label
        try:
            d = invoke(key,RUST,*args,"-s",seed,"--until",step)
            snap = d/"DATA/restart.rsdat"
            assert snap.stat().st_size
            if label == "model" and name in {"two_site", "unimol_state_change", "secretion_kd10"}:
                # The source ends at nItr-1. Select the inclusive endpoint
                # for one more update, both with and without a native cut.
                end = ["--mpi-inclusive", "--until", str(int(step)+1)]
                full = invoke(key+"_forward", RUST, *args, "-s", seed, *end)
                resumed = invoke(key+"_split", RUST, *args[:-2], "-r", snap, *end)
                identical([p/"DATA/restart.rsdat" for p in (full, resumed)], key+" next step")
            results.append((name,label,step,"ok"))
        except AssertionError as err:
            report = (CASES/key/"run.log").read_text(errors="replace").splitlines()
            message = (report[-1] if report else "no output").replace("\x00","?")[:250]
            print("FAILED",key,message,str(err)[:500])
            results.append((name,label,step,message))
(RUN/"imports.tsv").write_text("model\tpath\tstep\tresult\n"+"".join("\t".join(row)+"\n" for row in results))
assert len(results)==33 and all(row[-1]=="ok" for row in results)
print("PASS original input, JSON and new positional imports on 11 official archives")
