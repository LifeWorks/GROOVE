"""Two nearby rods capture independently before a change of their soluble rate."""
import csv
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
from itertools import product
import os
import shutil
from subprocess import TimeoutExpired
import traceback
from site_switch import cpp, root, rust
from surface_sequence import run
from surface_exchange import frames
from surface_rates import setup


def prepare(d,boundary,dx):
    sites = setup(d,boundary,"held",1,"keep")
    f = d/"model.inp"
    text = f.read_text().replace("onRate3DMacro = 2.0","onRate3Dka = 1e7").replace("offRateMacro = 1.0","offRatekb = 0")
    f.write_text(text)
    pos = (0.079+dx,0.057,-374.972) if boundary=="box" else (41.340,55.120,0.300+dx)
    name = d/"start.txt"
    name.write_text(name.read_text().splitlines()[0]+"\nATOM      2 COM    B     2    "+"".join(f"{v:8.3f}" for v in pos)+"\n")
    pair = next(s for s in text.splitlines() if "A(a) +" in s)
    for name,on in [("change","1"),("stop","0"),("active","10")]:
        (d/name).write_text(f"start reactions\n{pair}\n    onRate3Dka = {on}\n    offRatekb = 0\nend reactions\n")
    return sites


def counts(d,sites):
    with (d/"copy_numbers_time.dat").open() as f:
        header,*rows = csv.reader(f)
    result = {}
    for t,*values in rows:
        i = round(float(t)*1e7)
        m,a,x,b,y,am,ab,bm = map(int,values)
        assert a+ab==b+ab==x+am==y+bm==1 and m+am+bm==sites
        if i in result:
            assert values==result[i]
        result[i]=values
    return header,result


def compare(want,actual,sites,step,foreign=False):
    out = actual/"DATA" if foreign else actual
    header,ref = counts(want,sites)
    labels,rows = counts(out,sites)
    poses,xyz = frames(want),frames(out)
    assert header==labels and sorted(rows)==list(range(step,11))
    assert sorted(xyz)==list(range(step+int(foreign and step>0),11))
    for i in range(step,11):
        if ref[i]!=rows[i]:
            return f"count-{i}"
        if i>step:
            path = f"RESTARTS/rng_state{i}"
            if (actual/path).read_bytes()[:4996]!=(want/path).read_bytes()[:4996]:
                return f"rng-{i}"
        if i in xyz and poses[i]!=xyz[i]:
            return f"xyz-{i}"
    if (out/"final_coords.xyz").read_bytes()!=(want/"final_coords.xyz").read_bytes():
        return "last"
    return "ok"


def examine(boundary,dx,seed):
    d = root/f"{boundary}-{dx}-{seed}"
    sites = prepare(d,boundary,dx)
    initial = ["-s",str(seed),"-c","start.txt"]
    def solve(label,args,edits=(),end=None):
        cmd = [rust,"-f","model.inp","--serial-neighbors","--out",label]
        for edit in edits:
            cmd.extend(["-a",edit])
        if end is not None:
            cmd.extend(["--until",str(end),"--export-cpp"])
        run(d,label,[*cmd,*args])
    def native(label):
        return ["-r",label+"/restart.rsdat"]
    def serial(label):
        return ["--import-cpp",label+"/restart.dat","--cpp-rng",label+"/rng_state"]
    def state(label):
        return (d/label/"restart.rsdat").read_bytes()
    def returned(label,control):
        other = d/(label+"_back")
        other.mkdir()
        for f in ("restart.dat","rng_state"):
            shutil.copy(d/label/f,other)
        run(other,"cpp",[cpp,"-r","restart.dat","-s",str(seed)],timeout=180)
        return compare(d/control,other,sites,2,True)
    run(d,"fresh",[cpp,"-f","model.inp",*initial],timeout=180)
    solve("control",initial,end=10)
    solve("parent",initial,end=2)
    baseline = compare(d/"control",d,sites,0,True)
    reload = returned("parent","control")
    solve("split",native("parent"))
    assert state("split")==state("control")
    try:
        solve("import",["--import-cpp","RESTARTS/restart2.dat","--cpp-rng","RESTARTS/rng_state2"])
        original = compare(d/"control",d/"import",sites,2)
    except RuntimeError:
        original = "rejected"
    def series(label):
        return ",".join("".join(row[-3:]) for row in counts(d/label,sites)[1].values())
    result = [series("control"),baseline,original,reload]
    for mode in ("change","stop"):
        edits = [mode,"active"]
        label = mode+"_cut"
        solve(mode+"_first",native("parent"),edits[:1],2)
        solve(label,native(mode+"_first"),edits,2)
        solve(mode+"_direct",native("parent"),edits,10)
        solve(mode+"_native",native(label),edits)
        assert state(mode+"_native")==state(mode+"_direct")
        solve(mode+"_in",serial(label),edits)
        version = state(label).split()[1].decode()
        status = compare(d/(mode+"_direct"),d/(mode+"_in"),sites,2)
        back = returned(label,mode+"_direct")
        result.extend([version,series(mode+"_direct"),status,back,sha256(state(mode+"_direct")).hexdigest()])
    return result


def sample(key):
    try:
        return examine(*key)
    except (RuntimeError,AssertionError,TimeoutExpired):
        traceback.print_exc()
        return ["failed"]*14


if __name__=="__main__":
    groups = list(product(("box","sphere"),(1.35,1.8)))
    selected = int(os.environ.get("GROUP","0"))
    if selected:
        assert 1<=selected<=len(groups)
        groups = [groups[selected-1]]
    keys = [(b,dx,s) for b,dx in groups for s in (123,17,1,832,23,61,99,314)]
    with ThreadPoolExecutor(max_workers=2) as pool, (root/"surface_contacts.tsv").open("w") as out:
        w = csv.writer(out,delimiter="\t",lineterminator="\n")
        w.writerow("boundary dx seed control fresh original reload keep series resumed returned keep_sha stop after reopened back stop_sha".split())
        ok = 0
        for key,row in zip(keys,pool.map(sample,keys)):
            w.writerow([*key,*row])
            print(*key,*row[:4],*row[6:8],*row[11:13])
            out.flush()
            ok += all(row[i]=="ok" for i in (1,2,3,6,7,11,12))
        assert ok==len(keys),ok
