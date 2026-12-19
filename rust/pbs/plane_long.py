"""Compare sparse C++ checkpoint pairs on the 21,600-body plane."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import hashlib
import shutil
import subprocess
import sys

run, cpp, rust = map(Path, sys.argv[1:])
src = Path.cwd()


def launch(folder, binary, args):
    folder.mkdir(exist_ok=True)
    with (folder/"run.log").open("w") as log:
        subprocess.run([binary,*args], cwd=folder, check=True, stdout=log,
                       stderr=log, timeout=800)


def frames(path):
    with path.open("rb") as f:
        while True:
            size = f.readline()
            if not size:
                return
            assert int(size) == 46400, size
            step = int(f.readline().split()[-1])
            h = hashlib.sha256()
            for _ in range(46400):
                line = f.readline()
                assert line
                h.update(line)
            yield step,h.digest()


def same(a,b):
    with a.open("rb") as x, b.open("rb") as y:
        while True:
            data = x.read(65536)
            assert data == y.read(65536), (a,b)
            if not data:
                return


def trial(step):
    folder = run/str(step)
    folder.mkdir()
    ref = src/"RESTARTS"
    orig = (ref/f"restart{step}.dat",ref/f"rng_state{step}")

    def import_pair(name,pair,extra=()):
        launch(folder,rust,["-f",src/"cpp.inp","--serial-neighbors","--export-cpp",
                            "--import-cpp",pair[0],"--cpp-rng",pair[1],"--out",name,*extra])
    import_pair("save",orig,["--until",str(step)])
    converted = (folder/"save/restart.dat",folder/"save/rng_state")
    same(orig[1],converted[1])
    import_pair("direct",orig)
    import_pair("round",converted)
    launch(folder,rust,["-f",src/"cpp.inp","--serial-neighbors","--export-cpp",
                        "-r","save/restart.rsdat","--out","native"])
    for dest in ("round","native"):
        for file in ("trajectory.xyz","final_coords.xyz","copy_numbers_time.dat",
                     "event_counters_time.dat","rng_state","bound_pair_time.dat"):
            same(folder/"direct"/file,folder/dest/file)
    same(folder/"native/restart.rsdat",folder/"direct/restart.rsdat")
    match = dict(frames(folder/"direct/trajectory.xyz"))
    assert sorted(match) == list(range(step,101))
    xyz = next((i for i in sorted(match) if match[i]!=stock[i]),"-")
    rng = next((i for i in range(step+10,101,10) if (ref/f"rng_state{i}").read_bytes()
                != (folder/f"direct/RESTARTS/rng_state{i}").read_bytes()),"-")
    for name,pair in (("original",orig),("converted",converted)):
        dest=folder/name
        dest.mkdir()
        for path,file in zip(pair,("restart.dat","rng_state")):
            shutil.copyfile(path,dest/file)
        launch(dest,cpp,["-r","restart.dat","-s","123"])
    for file in ("DATA/trajectory.xyz","DATA/copy_numbers_time.dat","DATA/event_counters_time.dat"):
        same(folder/"original"/file,folder/"converted"/file)
    for i in range(step+10,101,10):
        same(folder/f"original/RESTARTS/rng_state{i}", folder/f"converted/RESTARTS/rng_state{i}")
    reloaded=dict(frames(folder/"original/DATA/trajectory.xyz"))
    assert sorted(reloaded)==list(range(step+1,101))
    reload_xyz=next((i for i in sorted(reloaded) if reloaded[i]!=stock[i]),"-")
    return step,101-step,xyz,rng,reload_xyz


launch(src,cpp,["-f","cpp.inp","-s","123"])
stock=dict(frames(src/"DATA/trajectory.xyz"))
assert sorted(stock)==list(range(101))
with ThreadPoolExecutor(3) as pool,(run/"plane.tsv").open("w") as f:
    print("split\tframes\tfirst_xyz_diff\tfirst_rng_diff\tstock_reload_diff",file=f,flush=True)
    for row in pool.map(trial,[10,50,90]):
        print(*row,sep="\t",file=f,flush=True)
        print(row)
