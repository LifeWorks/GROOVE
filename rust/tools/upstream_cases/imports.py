"""Inventory existing digital checkpoints on both model entry paths."""
import json
import os
from pathlib import Path
from runner import RUN, CASES, RUST, invoke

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
            assert (d/"DATA/restart.rsdat").stat().st_size
            results.append((name,label,step,"ok"))
        except AssertionError:
            report = (CASES/key/"run.log").read_text(errors="replace").splitlines()
            message = (report[-1] if report else "no output").replace("\x00","?")[:250]
            print("FAILED",key,message)
            results.append((name,label,step,message))
(RUN/"imports.tsv").write_text("model\tpath\tstep\tresult\n"+"".join("\t".join(row)+"\n" for row in results))
assert len(results)==33 and all(row[-1]=="ok" for row in results)
print("PASS original input, JSON and new positional imports on 11 official archives")
