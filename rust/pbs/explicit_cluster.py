"""Match explicit membrane and rotating sphere clusters against the serial control."""
import csv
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


def compare(path, slow):
    sphere = path.parent.name == "rotate_sphere"
    templates = Path("sample_inputs/gagsphere") if sphere else plane_templates
    case = ("sphere-" if sphere else "") + path.stem + ("-retry" if slow else "")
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
    if slow:
        lines[27] = "    onRate3Dka = 0.0001"
    text = "\n".join(lines).replace("start parameters",
        "start parameters\n    clusterOverlapCheck = true\n    RNGwrite = 1") + "\n"
    (work/"model.inp").write_text(text)
    args = ["-f","model.inp","-s","123"]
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
