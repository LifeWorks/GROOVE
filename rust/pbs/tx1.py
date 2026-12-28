"""Paired C++ and Rust restart matrix. Run inside tx1.pbs."""
from pathlib import Path
import subprocess
import shutil
import sys
from serial_diagnostic import serial_diagnostic

run, trace, plane = map(Path, sys.argv[1:])
cpp = run/"nerdss"
rust = run/"cargo/release/nerdss-rs"


def execute(folder, args, reason=None, *, reject_serial=False):
    with (folder/"log").open("w") as output:
        rc = subprocess.run(args, cwd=folder, stdout=output, stderr=output, timeout=180).returncode
    log = (folder/"log").read_text(errors="replace")
    if reject_serial:
        assert args[0] == rust and rc > 0 and any(map(serial_diagnostic, log.splitlines())), (folder,rc,log[-200:])
    elif reason:
        assert rc > 0 and reason in log, (folder,rc,log[-200:])
    else:
        assert rc == 0 and (args[0]!=cpp or "End simulation" in log), (folder,rc,log[-200:])


def staged(path, text, rng, model=None, reason=None):
    path.mkdir()
    shutil.copyfile(text,path/"restart.dat")
    shutil.copyfile(rng,path/"rng_state")
    execute(path,[cpp,"-r","restart.dat","-s","123"] + (["-f",model] if model else []),reason)
    return path


def closed_wall(src,folder,args,original):
    def frames(path):
        lines=path.read_text().splitlines()
        assert len(lines)%10==0
        result={}
        for k in range(0,len(lines),10):
            step=int(lines[k+1].split()[-1])
            pose=lines[k+2:k+10]
            assert sum(float(x)**2 for x in pose[0].split()[1:]) >= (400-1e-6)**2
            result[step]=pose
        return result

    execute(folder,[*args,"--import-cpp",src/"RESTARTS/restart1.dat",
                    "--cpp-rng",src/"RESTARTS/rng_state1","--out",folder/"closed"])
    reference=frames(folder/"closed/trajectory.xyz")
    assert frames(original/"DATA/trajectory.xyz")=={i:reference[i] for i in range(2,11)}
    # The patched reader must accept every corrected frame, including
    # the four previously rejected ones, and preserve the RNG stream.
    for i in range(2,11):
        execute(folder,[*args,"--import-cpp",original/f"RESTARTS/restart{i}.dat",
                        "--cpp-rng",original/f"RESTARTS/rng_state{i}",
                        "--until",str(i),"--out",folder/f"check-{i}"])
    with (run/"wall.tsv").open("w") as out:
        print("seed","frames","minimum_radius",sep="\t",file=out)
        for seed in (1,17,123,4096):
            dest=folder/f"seed-{seed}"
            dest.mkdir()
            for mol in src.glob("*.mol"):
                shutil.copy(mol,dest)
            inp=dest/"wall.inp"
            inp.write_text((src/"cpp.inp").read_text().replace("nItr = 11","nItr = 501")
                           .replace("checkPoint = 1","checkPoint = 50"))
            opts=["-f",inp,"-c",src/"start.txt","-s",str(seed)]
            execute(dest,[cpp,*opts])
            execute(dest,[rust,*opts,"--serial-neighbors","--out","rs"])
            a,b=frames(dest/"DATA/trajectory.xyz"),frames(dest/"rs/trajectory.xyz")
            assert sorted(a)==list(range(501)) and a==b, (seed,next((k for k in a if a[k]!=b[k]),None))
            for i in range(50,501,50):
                fn=f"RESTARTS/rng_state{i}"
                assert (dest/fn).read_bytes()==(dest/"rs"/fn).read_bytes()
            print(seed,len(a),min(sum(float(x)**2 for x in p[0].split()[1:])**.5
                                  for p in a.values()),sep="\t",file=out,flush=True)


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
    execute(folder,[*args,"--import-cpp",second,"--cpp-rng",original/"RESTARTS/rng_state2",
                    "--until","3","--out",folder/"back"])
    assert (folder/"back/rng_state").read_bytes()==(data/"rng_state3").read_bytes()
    if src.name=="outside3":
        closed_wall(src,folder,args,original)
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
                            "--out",folder/f"rust-bad-{i}"],reject_serial=True)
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
