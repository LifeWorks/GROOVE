"""Match explicit membrane and rotating sphere clusters against the serial control."""
import csv
import math
import os
from pathlib import Path
import shutil
import subprocess

root = Path.cwd().parent
fixture = Path("rust/tests/fixtures/explicit_plane")
plane_templates = Path("sample_inputs/clathrin_coat/flat_clat-ap2-pip2.dir")
cpp = root/"cpp"
rust = root/"cargo/debug/nerdss-rs"


def execute(folder, name, args):
    with (folder/(name+".log")).open("w") as out:
        return subprocess.run(args, cwd=folder, stdout=out, stderr=out, timeout=45).returncode


def compare(path, slow, dense=None):
    sphere = path.parent.name == "rotate_sphere"
    templates = Path("sample_inputs/gagsphere") if sphere else plane_templates
    case = ("sphere-" if sphere else "") + path.stem + ("-retry" if slow else "")
    seed=123
    if dense:
        n,radius,seed=dense
        case=f"large-dense-{n}-{radius}-{seed}"
    work = root/case
    work.mkdir()
    for p in templates.glob("*.mol"):
        shutil.copy(p,work)
    source = "parms.inp" if sphere or case.startswith("large") else "parms_clath_ap_pip.inp"
    lines = (templates/source).read_text().splitlines()
    changes, coordinates, _ = path.read_text().split("---\n")
    for change in changes.splitlines():
        index, value = change.split(" ",1)
        if index.startswith("+"):
            lines.insert(int(index[1:]), value)
        else:
            lines[int(index)] = value
    if dense:
        lines[19] = f"    pip2 : {n}"
        points = [("pip2",radius*math.cos(2*math.pi*i/n),radius*math.sin(2*math.pi*i/n),-500)
                  for i in range(n)]
        points.extend([("ap2",0,0,-495.85),("clat",30,0,0)])
        if os.getenv("CROWDED_PLANE") == "1":
            # Orientations for the supplied centers at seed 123, from
            # the initial frames of the 9bx calibration runs.
            x,y,dz = {12:(0.315177,-2.225519,-1.986889),
                      16:(2.379110,-0.541582,-1.745429),
                      30:(-2.773259,0.549317,-1.003636)}[n]
            points[-2] = ("ap2", -x, -y, -499.75-dz)
            adapter = work/"ap2.mol"
            adapter.write_text(adapter.read_text().replace("[25.0,25.0,25.0]", "[0.01,0.01,0.01]")
                               .replace("[0.5,0.5,0.5]", "[0.0005,0.0005,0.0005]"))
        coordinates = "".join(f"ATOM  {j:5d} COM  {kind:4} {j:4d}    {x:8.3f}{y:8.3f}{z:8.3f}\n"
                              for j,(kind,x,y,z) in enumerate(points,1))
    if slow:
        lines[27] = "    onRate3Dka = 0.0001"
    text = "\n".join(lines).replace("start parameters",
        "start parameters\n    clusterOverlapCheck = true\n    RNGwrite = 1") + "\n"
    (work/"model.inp").write_text(text)
    args = ["-f","model.inp","-s",str(seed)]
    if coordinates.strip():
        (work/"coords").write_text(coordinates)
        args += ["-c","coords"]
    for name,cmd in [("cpp",[cpp,*args]),("rust",[rust,*args,"--out","rs","--serial-neighbors"])]:
        if execute(work,name,cmd):
            return [case,name+"-failed","-","-","-","-"]
    expected, actual = work/"DATA", work/"rs"
    def counts(d):
        return (d/"copy_numbers_time.dat").read_text().splitlines()[1:]
    def frames(d):
        data = (d/"trajectory.xyz").read_bytes().splitlines()
        frames = []
        while data:
            n = int(data[0])+2
            frames.append(data[:n])
            data = data[n:]
        return frames
    def first(get):
        a,b = get(expected), get(actual)
        assert len(a)==12 and len(b)==11 and a[-1]==a[-2]
        return next((i for i,(l,r) in enumerate(zip(a,b)) if l!=r), "-")
    xyz, count = first(frames), first(counts)
    rng = next((i for i in range(1,11) if (work/f"RESTARTS/rng_state{i}").read_bytes()[:4996]
                != (actual/f"RESTARTS/rng_state{i}").read_bytes()[:4996]),"-")
    split = execute(work,"prefix",[rust,*args,"--serial-neighbors","--out","prefix","--until","3"])
    if not split:
        split = execute(work,"suffix",[rust,"-f","model.inp","--serial-neighbors","--out","suffix",
                                       "-r","prefix/restart.rsdat"])
    same = not split and (work/"suffix/restart.rsdat").read_bytes()==(actual/"restart.rsdat").read_bytes()
    return [case,"same" if xyz==count==rng=="-" and same else "different",xyz,count,rng,int(same)]


if os.getenv("CROWDED_PLANE")=="1":
    with (root/"crowded_plane.tsv").open("w") as out:
        table=csv.writer(out,delimiter="\t",lineterminator="\n")
        table.writerow("points radius seed result xyz count rng native contacts attempts fallback".split())
        exhausted = 0
        for n in (12,16,30):
            for radius in (1.0,1.05,1.15,1.3):
                case,*row = compare(fixture/"large_plane_held.case",True,(n,radius,123))
                log=root/case/"rust.log"
                stats=[tuple(map(int,line.split()[1:])) for line in log.read_text().splitlines()
                       if line.startswith("sweep ")] if log.exists() else []
                metrics = [max((s[i] for s in stats),default=0) for i in (0,2)]
                metrics.append(sum(s[2] == 100 for s in stats))
                table.writerow([n,radius,123,*row,*metrics])
                print(n,radius,123,*row,*metrics)
                out.flush()
                assert row == ["same","-","-","-",1] and metrics[0] == n, case
                assert metrics[1] <= 100 and (metrics[1] == 100) == bool(metrics[2])
                exhausted += bool(metrics[2])
        assert exhausted == 9, exhausted
    raise SystemExit

if os.getenv("DENSE_PLANE")=="1":
    with (root/"dense_plane.tsv").open("w") as out:
        table=csv.writer(out,delimiter="\t",lineterminator="\n")
        table.writerow("points radius seed result xyz count rng native contacts substeps attempts".split())
        for n in (12,15,16,20,30,31,32,64):
            for radius in (2,4):
                for seed in (1,123):
                    case,*row=compare(fixture/"large_plane_held.case",True,(n,radius,seed))
                    log=root/case/"rust.log"
                    stats=[tuple(map(int,line.split()[1:])) for line in log.read_text().splitlines()
                           if line.startswith("sweep ")] if log.exists() else []
                    metrics=[max(c) for c in zip(*stats)] if stats else [0,0,0]
                    table.writerow([n,radius,seed,*row,*metrics])
                    print(n,radius,seed,*row,*metrics)
                    out.flush()
                    assert row == ["same","-","-","-",1], (case,row)
                    assert metrics[:2] == [n,10 if n>30 else 1], (case,metrics)
    raise SystemExit


with (root/"cluster.tsv").open("w") as out:
    table = csv.writer(out,delimiter="\t",lineterminator="\n")
    table.writerow("case result xyz count rng native".split())
    statuses = []
    for case in sorted(fixture.glob("*.case")) + sorted(fixture.with_name("rotate_sphere").glob("*.case")):
        for slow in ([False,True] if case.stem.endswith(("plane_held","chain_held")) else [False]):
            row = compare(case,slow)
            table.writerow(row)
            out.flush()
            print(*row)
            statuses.append(row[1])
    assert len(statuses)==51 and set(statuses)=={"same"}
