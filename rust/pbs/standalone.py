"""Compare the C++ and Rust -r paths without access to original model files."""
from pathlib import Path
from hashlib import sha256
from subprocess import run
import shutil
import sys

work, cpp, rust = map(Path, sys.argv[1:])
fixture = Path("rust/tests/fixtures/labeled_pair")


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def execute(folder, command, name):
    with (folder / (name + ".log")).open("wb") as log:
        run(command, cwd=folder, check=True, stdout=log, stderr=log, timeout=180)


def trajectory(path):
    rows = iter(path.read_bytes().splitlines(keepends=True))
    result = {}
    repeated = 0
    for count in rows:
        title = next(rows)
        assert title.startswith(b"iteration:")
        step = int(title.split()[-1])
        frame = count + title + b"".join(next(rows) for _ in range(int(count)))
        if step in result:
            assert step == 10 and result[step] == frame
            repeated += 1
        else:
            result[step] = frame
    assert repeated <= 1
    return result, repeated


def records(path):
    header, *rows = path.read_bytes().splitlines(keepends=True)
    duplicates = int(len(rows) > 1 and rows[-1] == rows[-2])
    if duplicates:
        rows.pop()
    return header, rows, duplicates


def compare(name, edited, out, evidence):
    folder = work / name
    folder.mkdir()
    shutil.copy(fixture / "bound.txt", folder / "restart.dat")
    shutil.copy(fixture / "bound.bin", folder / "rng_state")
    args = ["-r", "restart.dat"]
    if edited:
        (folder / "hold.inp").write_text(
            "start reactions\n"
            "A(ser~P)+A(ser~U)<->A(ser~P!1).A(ser~U!1)\n"
            "onRate3Dka=100000000\noffRatekb=0\nend reactions\n"
        )
        args += ["-a", "hold.inp"]
    # Each process uses a fresh directory with the same starting files.
    reference = work / (name + "-cpp")
    shutil.copytree(folder, reference)
    execute(reference, [cpp, *args, "-s", "123"], "cpp")
    execute(folder, [rust, *args, "--out", "direct", "--export-cpp"], "rust")
    execute(folder, [rust, *args, "--out", "partial", "--until", "5"], "prefix")
    execute(folder, [rust, "--cpp-model", "restart.dat", "-r", "partial/restart.rsdat",
                     *args[2:], "--out", "tail", "--export-cpp"], "tail")
    actual, baseline = folder / "direct", reference / "DATA"
    outcomes = []
    for file in ["restart.rsdat", "rng_state", "final_coords.xyz"]:
        outcomes.append((actual / file).read_bytes() == (folder / "tail" / file).read_bytes())
    ca, ct, cd = records(baseline / "copy_numbers_time.dat")
    ra, rt, rd = records(actual / "copy_numbers_time.dat")
    counts = ca == ra and ct == rt and len(ct) == 10
    xc, dc = trajectory(baseline / "trajectory.xyz")
    xr, dr = trajectory(actual / "trajectory.xyz")
    assert set(xc) in (set(range(2,11)),set(range(1,11)))
    assert set(xr) == set(range(1,11))
    exact_frames = sum(frame == xr[step] for step,frame in xc.items())
    streams = 0
    for step in range(2,11):
        a = reference / "RESTARTS" / ("rng_state%d" % step)
        b = actual / "RESTARTS" / ("rng_state%d" % step)
        streams += a.read_bytes() == b.read_bytes()
    terminal = (baseline / "rng_state").read_bytes() == (actual / "rng_state").read_bytes()
    for tree, label in [(baseline,"cpp"),(actual,"rust")]:
        for file in ["copy_numbers_time.dat","trajectory.xyz","rng_state","final_coords.xyz","restart.dat"]:
            print(name,label,file,digest(tree/file),sep="\t",file=evidence,flush=True)
    print(name,len(ct),int(counts),cd,rd,len(xc),exact_frames,dc,dr,streams,int(terminal),sum(outcomes),
          sep="\t",file=out,flush=True)
    return counts and exact_frames == len(xc) and streams == 9 and terminal and all(outcomes)


with (work / "historical.tsv").open("w") as out:
    print("file","geometry","template_flags","missing","sha256",sep="\t",file=out)
    paths = sorted(Path("sample_inputs").glob("*/4-runRemodelingSim/restart*.dat"))
    assert len(paths) == 3
    for file in paths:
        lines = file.read_bytes().splitlines()[:36]
        n = next(i for i, row in enumerate(lines) if row.strip() == b"#MolTemplates")
        geom = next(row for row in lines if row.startswith(b"implicitLipidsParams"))
        missing = [key for key in ["accocDissocWrite","RNGwrite","bondedComplexWrite"]
                   if not any(row.startswith(key.encode()) for row in lines[:n])]
        row = len(geom.split())-2,len(lines[n+6].split()),len(missing)
        assert row == (5,7,3)
        print(file.name,row[0],row[1],",".join(missing),digest(file),sep="\t",file=out)

with (work / "comparison.tsv").open("w") as out, (work / "evidence.tsv").open("w") as evidence:
    print("run","rows","counts_exact","cpp_count_dup","rust_count_dup","frames","exact_frames",
          "cpp_xyz_dup","rust_xyz_dup","rng_steps","final_rng","native_files",sep="\t",file=out)
    print("run","engine","file","sha256",sep="\t",file=evidence)
    verdicts=[compare("binding",False,out,evidence),compare("edited",True,out,evidence)]
print((work / "comparison.tsv").read_text(),end="")
assert all(verdicts)
