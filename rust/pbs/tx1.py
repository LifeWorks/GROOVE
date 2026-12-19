"""Paired C++ and Rust restart matrix. Run inside tx1.pbs."""
from pathlib import Path
import subprocess
import shutil
import sys

run, trace, plane = map(Path, sys.argv[1:])
cpp = run/"nerdss"
rust = run/"cargo/release/nerdss-rs"


def execute(folder, args, reason=None):
    with (folder/"log").open("w") as output:
        rc = subprocess.run(args, cwd=folder, stdout=output, stderr=output, timeout=180).returncode
    log = (folder/"log").read_text(errors="replace")
    if reason:
        assert rc > 0 and reason in log, (folder,rc,log[-200:])
    else:
        assert rc == 0 and (args[0]!=cpp or "End simulation" in log), (folder,rc,log[-200:])


def staged(path, text, rng, model=None, reason=None):
    path.mkdir()
    shutil.copyfile(text,path/"restart.dat")
    shutil.copyfile(rng,path/"rng_state")
    execute(path,[cpp,"-r","restart.dat","-s","123"] + (["-f",model] if model else []),reason)
    return path


def check(src, legacy):
    folder = run/"results"/src.name
    folder.mkdir()
    inp = src/"cpp.inp"
    data = src/"RESTARTS"
    first = data/"restart1.dat"
    rng = data/"rng_state1"
    original = staged(folder/"original",first,rng,inp if legacy else None)
    args = [rust,"-f",inp,"--serial-neighbors","--export-cpp"]
    save = folder/"save"
    execute(folder,[*args,"--import-cpp",first,"--cpp-rng",rng,"--until","1","--out",save])
    assert b" TX1 " in (save/"restart.dat").read_bytes()
    converted = staged(folder/"converted",save/"restart.dat",save/"rng_state")
    second = original/"RESTARTS/restart2.dat"
    assert b" TX1 " in second.read_bytes()
    reload = staged(folder/"reload",second,original/"RESTARTS/rng_state2")
    for file in ["trajectory.xyz","copy_numbers_time.dat","event_counters_time.dat"]:
        assert (original/"DATA"/file).read_bytes()==(converted/"DATA"/file).read_bytes(),(src,file)
    for i in range(2,11):
        for path in [original,converted]+([reload] if i>2 else []):
            f=f"RESTARTS/rng_state{i}"
            assert (src/f).read_bytes()==(path/f).read_bytes(),(path,i)
    if src.name!="outside3":
        execute(folder,[*args,"--import-cpp",second,"--cpp-rng",original/"RESTARTS/rng_state2",
                        "--until","3","--out",folder/"back"])
        assert (folder/"back/rng_state").read_bytes()==(data/"rng_state3").read_bytes()
    if src.name=="inside":
        staged(folder/"missing",first,rng,reason="legacy file needs")
        bad=folder/"mismatch.inp"
        bad.write_text(inp.read_text().replace("offRatekb = 50.0","offRatekb = 51.0"))
        staged(folder/"wrong-rate",first,rng,bad,"different transfer rates")
        for i,change in enumerate([lambda s:s.replace(" TX1 "," TX2 "),
                                   lambda s:s.split(" TX1 ")[0]+" TX1 1 1 2",
                                   lambda s:s.replace(" cd1 "," nonexistent ",1),
                                   lambda s:s+" extra"]):
            rows=(save/"restart.dat").read_text().splitlines(keepends=True)
            index=next(i for i,r in enumerate(rows) if " TX1 " in r)
            rows[index]=change(rows[index].rstrip())+"\n"
            corrupted=folder/"bad.dat"
            corrupted.write_text("".join(rows))
            staged(folder/f"bad-{i}",corrupted,rng,reason="Invalid compartment restart")
            execute(folder,[*args,"--import-cpp",corrupted,"--cpp-rng",rng,
                            "--out",folder/f"rust-bad-{i}"],"nerdss-rs:")
    print(src.name,"legacy" if legacy else "TX1","ok",sep="\t",file=out,flush=True)


(run/"results").mkdir()
with (run/"tx1.tsv").open("w") as out:
    print("case\tformat\tresult",file=out)
    for src in sorted(p.parent for p in trace.glob("*/cpp.inp")):
        check(src,True)
    for name,site,base in [("outer_cd2","cd2","outside"),("inner_cd3","cd3","inside"),
                           ("inner_td1","td1","inside"),("mixed_td2","td2","inside")]:
        src = run/("fresh_"+name)
        src.mkdir()
        source=trace/base
        for mol in source.glob("*.mol"):
            shutil.copy(mol,src)
        text=(source/"cpp.inp").read_text().replace("(cd1) + compartment()",f"({site}) + compartment()")
        text=text.replace("sigma = 1.0","sigma = 1.2",1).replace("compartmentSiteD = 1","compartmentSiteD = 2")
        text=text.replace("compartmentSiteRho = 0.02","compartmentSiteRho = 0.03")
        if name.startswith("mixed"):
            text=text.replace("clat : 0","clat : 4").replace("clatComp : 1","clatComp : 6")
        (src/"cpp.inp").write_text(text)
        execute(src,[cpp,"-f","cpp.inp","-s","123"])
        assert f" {site} {site} ".encode() in (src/"RESTARTS/restart1.dat").read_bytes()
        check(src,False)
    plain=staged(run/"noncompartment",plane/"RESTARTS/restart2.dat",plane/"RESTARTS/rng_state2")
    assert (plain/"RESTARTS/rng_state3").read_bytes()==(plane/"RESTARTS/rng_state3").read_bytes()
    print("plane\tlegacy\tok",file=out)
