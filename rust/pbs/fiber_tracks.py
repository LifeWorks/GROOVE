"""One soluble molecule can leave either of two tracks or visit a third track."""
import csv
from itertools import product
import math
from pathlib import Path
import shutil
import subprocess

from site_switch import cpp, rust, exchange, root


fixture = Path("rust/tests/fixtures/fiber/competition")
directions = {"y":(1,0),"z":(0,1),"diagonal":(.6,.8)}
orders = {"ARB":"RA","RAB":"AR","BRAS":"SAR","BSRA":"ARS"}


def prepare(order, direction, rate, seed):
    directory = root/f"{order}-{direction}-{rate}-{seed}"
    directory.mkdir()
    for name in "ARB":
        shutil.copyfile(fixture/(name+".mol"),directory/(name+".mol"))
    if "S" in order:
        text = (fixture/"A.mol").read_text().replace("Name    = A","Name    = S")
        (directory/"S.mol").write_text(text)
    model = (fixture/"transfer.inp").read_text().replace("nItr = 11","nItr = 33")
    model = model.replace("offRatekb = 10000000","offRatekb = "+rate)
    leading = model.split("start molecules")[0]
    reaction = model.split("start reactions\n")[1].split("end reactions")[0]
    channel = reaction[reaction.index("    A(a)"):]
    rules = {"A":channel,"R":reaction[:reaction.index("    A(a)")],"S":channel.replace("A(","S(")}
    lines = ["start molecules",*(f"    {s} : 1" for s in order),"end molecules","start reactions"]
    model = leading + "\n".join(lines)+"\n"+"".join(rules[s] for s in orders[order])+"end reactions\n"
    (directory/"model.inp").write_text(model)
    y,z = directions[direction]
    tracks = {"A":(-2*y,-2*z),"R":(2*y,2*z),"S":(-3.5*z,3.5*y),"B":(0,0)}
    with (directory/"coords").open("w") as f:
        for i,name in enumerate(order,1):
            a,b = tracks[name]
            f.write(f"ATOM  {i:5d} COM  {name:4} {i:4d}    {0:8.3f}{a:8.3f}{b:8.3f}\n")
    # Compare fixed axes to the three-decimal coordinates supplied to
    # both solvers. The diagonal third track includes -3.5 * 0.8.
    stored = {}
    for line in (directory/"coords").read_text().splitlines():
        stored[line[17:21].strip()] = (float(line[38:46]),float(line[46:54]))
    assert set(stored) == set(order)
    return directory,stored


def read(path,order,tracks):
    with (path/"copy_numbers_time.dat").open() as f:
        names,*rows = csv.reader(f)
    assert len(rows) in (33,34) and len(names) == 2*len(order)
    if len(rows) > 33:
        assert rows[32] == rows[33]
    trace = ""
    for row in rows[:33]:
        counts = list(map(int,row[1:]))
        assert all(n in (0,1) for n in counts)
        occupied = [name[0] for name,n in zip(names[1:],counts) if "!" in name and n]
        assert len(occupied) <= 1 and all(k in orders[order] for k in occupied)
        bound = occupied[0] if occupied else "."
        for name,n in zip(names[1:],counts):
            if "!" not in name:
                assert n == (bound == "." or name[0] not in (bound,"B"))
        trace += bound
    lines = (path/"trajectory.xyz").read_text().splitlines()
    frames = []
    width = len(order)*2+2
    assert len(lines) in (width*33,width*34)
    max_error = 0.
    for t in range(33):
        block = lines[width*t:width*(t+1)]
        assert block[1] == f"iteration: {t}" and int(block[0]) == 2*len(order)
        frame = {}
        for i in range(2,len(block),2):
            name,*pos = block[i].split()
            assert block[i].split() == block[i+1].split() and name not in frame
            frame[name] = tuple(map(float,pos))
        assert set(frame) == set(order)
        for name in orders[order]:
            assert frame[name][1:] == tracks[name]
        if trace[t] != ".":
            dist = math.dist(frame[trace[t]],frame["B"])
            max_error = max(max_error,abs(dist-2))
            if t and trace[t] == trace[t-1]:
                assert frame["B"][1:] == frames[-1]["B"][1:]
        frames.append(frame)
    return trace,frames,max_error


def compare(order,direction,rate,seed):
    d,tracks = prepare(order,direction,rate,seed)
    start = ["-c","coords"]
    opts = ["--serial-neighbors"]
    args = ["-f","model.inp","-s",str(seed),*start]
    for name,command in (("rust",[rust,*args,*opts,"--out","rs"]),("cpp",[cpp,*args])):
        with (d/f"{name}.log").open("w") as log:
            rc = subprocess.run(command,cwd=d,stdout=log,stderr=log,timeout=60).returncode
        if rc:
            return [name+"-failed"]+["-"]*10
    ref,old,prior_error = read(d/"DATA",order,tracks)
    current,frames,error = read(d/"rs",order,tracks)
    assert error <= 2e-6, (d,error)
    xyz = next((t for t in range(33) if old[t] != frames[t]),"-")
    rng = next((i for i in range(1,33) if (d/f"RESTARTS/rng_state{i}").read_bytes()[:4996] !=
                (d/f"rs/RESTARTS/rng_state{i}").read_bytes()[:4996]),"-")
    step = 3 if seed in (1,17,123,29) else 8
    directions = []
    last = 0
    for i,state in enumerate(current):
        if state != ".":
            if last and current[last] != state:
                assert i > last+1
                directions.append(current[last]+state)
            last = i
    return [ref,current,xyz,rng,step,*exchange(d,seed,start,opts,step=step),
            ",".join(directions) or "-",prior_error,error]


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    with (root/"tracks.tsv").open("w") as f:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        out.writerow(("order axis rate seed cpp rust xyz rng step native from_cpp to_cpp "
                      "recapture cpp_nm rust_nm").split())
        for key in product(orders,directions,("1e7","1e9"),(1,2,7,17,123,832,29,83)):
            print(*key)
            out.writerow([*key,*compare(*key)])
            f.flush()
