"""Two soluble partners competing on two or three tracks with two axial sites each."""
from collections import Counter
import csv
from itertools import product
import math
from pathlib import Path
import shutil
import subprocess

from fiber_tracks import prepare, orders
from fiber_seams import positions, records, keys, digest, radius
from site_switch import cpp, rust, root

seeds = (1,2,7,17,123,832,29,83)
end = 32


def input_case(order, spacing, rate, seed):
    direction = "y" if seeds.index(seed)%2 == 0 else "diagonal"
    folder, tracks = prepare(order, direction, rate, seed)
    d = folder.with_name(folder.name+f"-{spacing}")
    folder.rename(d)
    model = d/"model.inp"
    text = model.read_text()
    for name in order:
        text = text.replace(f"    {name} : 1\n",f"    {name} : 2\n")
    model.write_text(text)
    names = "".join(s*2 for s in order)
    with (d/"coords").open("w") as f:
        for i,name in enumerate(names):
            x = spacing*(i%2-.5)
            y,z = tracks[name]
            f.write(f"ATOM  {i+1:5d} COM  {name:4} {i+1:4d}    {x:8.3f}{y:8.3f}{z:8.3f}\n")
    return d,names,tracks


def read_counts(directory, start):
    with (directory/"copy_numbers_time.dat").open() as f:
        header,*values = csv.reader(f)
    if len(values) == end+2-start:
        assert values[-1] == values[-2]
        values.pop()
    assert len(values) == end+1-start
    result = {}
    for t,r in enumerate(values,start):
        assert abs(float(r[0])-t*1e-7) < 1e-15
        result[t] = {key:int(x) for key,x in zip(header[1:],r[1:])}
        assert len(result[t]) == len(header)-1 == len(r)-1
    return result


def read_xyz(directory, start, names):
    width = 2+len(names)*2
    rows = (directory/"trajectory.xyz").read_text().splitlines()
    if len(rows) == width*(end+2-start):
        assert rows[-width:] == rows[-width*2:-width]
        rows = rows[:-width]
    assert len(rows) == width*(end+1-start)
    result = {}
    for t in range(start,end+1):
        offset = width*(t-start)
        assert rows[offset+1] == f"iteration: {t}" and int(rows[offset]) == width-2
        frame = rows[offset+2:offset+width]
        assert frame[::2] == frame[1::2]
        assert "".join(row.split()[0] for row in frame[::2]) == names
        result[t] = frame[::2]
    return result


def geometry(points, names, tracks, counts, printed):
    assert sorted(points) == list(range(len(names)))
    bound, free, errors = set(), {}, [0.]
    for i, (kind,p,mate) in points.items():
        name = names[i]
        assert all(math.isfinite(x) for x in p)
        assert max(abs(float(x)-y) for x,y in zip(printed[i].split()[1:],p)) < 5.001e-7
        if name != "B":
            assert p[1:] == tracks[name]
        if mate is not None:
            assert points[mate][2] == i and (names[mate] == "B") != (name == "B")
        if name == "B":
            if mate is not None:
                bound.add((i,mate))
                errors.append(abs(math.dist(points[mate][1],p)-2.))
            else:
                for j,(_,q,other) in points.items():
                    if names[j] != "B" and other is None:
                        free[i,j] = math.dist(p,q)
    active = Counter(names[j] for _,j in bound)
    active["B"] = len(bound)
    for label,value in counts.items():
        expected = active[label[0]] if "!" in label else 2-active[label[0]]
        assert value == expected, (label,value,expected)
    hits = {k for k,x in free.items() if x < radius}
    deep = {k for k,x in free.items() if x < 2-2e-9}
    return bound,(len(free),min(free.values(),default=math.inf),keys(hits),keys(deep),max(errors))


def command(d, log, args):
    with (d/(log+".log")).open("w") as out:
        return subprocess.run(args,cwd=d,stdout=out,stderr=out,timeout=90).returncode


def run(key, detail):
    order,spacing,rate,seed = key
    d,names,tracks = input_case(*key)
    cut = 3 if seed in (1,17,123,29) else 8
    args = ["-f","model.inp","-s",str(seed),"-c","coords"]
    if command(d,"cpp",[cpp,*args]):
        return [d.name,*key,cut,"cpp-failed"]
    for source,target in ((f"restart{cut}.dat","cpp.dat"),(f"rng_state{cut}","cpp.rng")):
        shutil.copyfile(d/"RESTARTS"/source,d/target)
    test = root/"cargo/debug/examples/fiber_seams"
    if command(d,"direct",[test,str(seed),str(cut)]):
        return [d.name,*key,cut,"direct-failed"]
    split = command(d,"split",[rust,*args,"--serial-neighbors","--until",str(cut),
                                "--export-cpp","--out","split"])
    returned = False
    if not split:
        back = d/"back"
        back.mkdir()
        for file in ("restart.dat","rng_state"):
            shutil.copy(d/"split"/file,back)
        returned = not command(back,"return",[cpp,"-r","restart.dat","-s",str(seed)])
    kinds = [order.index(name) for name in names]
    data = records(d,kinds)
    imported = ("import",cut) in data
    views = {}
    for origin,folder,rng,start in (("cpp","DATA",".",0),("direct","rs","rs",0),
                                    ("import","import","import",cut),("return","back/DATA","back",cut)):
        if (origin == "import" and not imported) or (origin == "return" and not returned):
            continue
        first = start+int(origin == "return")
        trajectory = read_xyz(d/folder,first,names)
        counts = read_counts(d/folder,start)
        samples = {}
        old = set()
        for t in range(max(1,first),end+1):
            points = (positions(d/rng/f"RESTARTS/restart{t}.dat") if origin in ("cpp","return")
                      else data[origin,t])
            assert [points[i][0] for i in range(len(names))] == kinds
            links,summary = geometry(points,names,tracks,counts[t],trajectory[t])
            state = digest(d/rng/f"RESTARTS/rng_state{t}") if t > start else "-"
            detail.writerow([d.name,origin,t,keys(links),keys(old-links),*summary,state])
            samples[t] = links,state
            old = links
        views[origin] = counts,trajectory,samples
    def delta(source,target):
        if source not in views:
            return ["na"]*4
        c,x,p = views[source]
        ref,coord,records = views[target]
        return [next((t for t in c if c[t] != ref[t]),"-"),
                next((t for t in x if x[t] != coord[t]),"-"),
                next((t for t in p if p[t][0] != records[t][0]),"-"),
                next((t for t in p if p[t][1] != "-" and p[t][1] != records[t][1]),"-")]
    reason = (d/"reason").read_text() if not imported else "-"
    return [d.name,*key,cut,"ok",1,int(imported),int(returned),reason,
            *delta("cpp","direct"),*delta("import","direct"),*delta("return","direct"),
            *delta("import","cpp")]


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    with (root/"crowd.tsv").open("w") as f, (root/"crowd_steps.tsv").open("w") as g:
        out,detail = [csv.writer(file,delimiter="\t",lineterminator="\n") for file in (f,g)]
        columns = "case order spacing rate seed cut result native imported returned reason".split()+[
            mode+"_"+k for mode in ("fresh","import","return","parent") for k in ("counts","xyz","links","rng")]
        out.writerow(columns)
        detail.writerow("case origin step bonds lost free nearest conflicts deep bound_error rng".split())
        failed = 0
        for key in product(orders,(4,16),("0","1e7","1e9"),seeds):
            row = run(key,detail)
            print(*row)
            failed += int(row[6] != "ok")
            out.writerow(row+["na"]*(len(columns)-len(row)))
            f.flush()
            g.flush()
        if failed:
            raise SystemExit(f"{failed} incomplete runs")
