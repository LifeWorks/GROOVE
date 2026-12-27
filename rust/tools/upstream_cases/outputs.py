"""1.4 schedule and state-composition checks, plus an upstream model load probe."""
from collections import Counter
import csv
import json
from pathlib import Path
import re
import subprocess

from runner import CASES, CPP, CPP_MPI, RUST, MPI, TEST, RUN, DATA, identical, invoke

sample = RUN / "upstream/sample_inputs/VALIDATE_SUITE/unimol_state_change_reversible"
hist = "histogram_complexes_time.dat"
hflag = "    histogramMolStates = true"
mode = ["--nerdss-1.4"]
pair = TEST / "pair"
text = (pair / "short.inp").read_text()
stop = text.replace("timeWrite = 1", "timeWrite = 0").replace(
    "trajWrite = 1", "trajWrite = -2").replace("restartWrite = 1000000",
    "restartWrite = 0\n    pdbWrite = 0\n    checkPoint = 0\n    transitionWrite = 0\n    bondedComplexWrite = 0")
live = text.replace("timeWrite = 1", "timeWrite = 3").replace(
    "trajWrite = 1", "trajWrite = 4").replace("restartWrite = 1000000",
    "restartWrite = 9\n    pdbWrite = 3\n    checkPoint = 6\n    transitionWrite = 3\n    bondedComplexWrite = 4")
names = [("rust", RUST), ("workers", MPI), ("cpp", CPP), ("upmpi", CPP_MPI)]


def bins(path):
    frames = []
    for line in path.read_text().splitlines():
        if line.startswith("Time (s):"):
            frames.append(Counter())
        elif line.strip():
            count, rest = line.split(None, 1)
            key = tuple(sorted(re.findall(r"(\S+):\s+([0-9]+)\.", rest)))
            assert key, line
            frames[-1][key] += int(count)
    return frames


def ticks(path, how):
    rows = path.read_text().splitlines()
    if how == "frames":
        return [int(r.split()[-1]) for r in rows if r.startswith("iteration:")]
    if how == "transition":
        return [round(float(r.split()[-1])*1e7) for r in rows if r.startswith("time:")]
    return [round(float(r[0])*1e7) for r in list(csv.reader(rows))[1:] if r]


def inventory(d):
    result = {}
    for pattern, key in [("copy_numbers_time*.dat", "counts"), ("trajectory*.xyz", "frames"),
                         ("transition_matrix_time*.dat", "transition")]:
        for p in sorted(d.glob(pattern)):
            result[p.name] = ticks(p, key)
    for pattern in ["PDB/*", "COMPLEXES/*", "restart*", "RESTARTS/*", "../RESTARTS/*"]:
        result[pattern] = sorted(p.name for p in d.glob(pattern))
    return result


def schedules():
    for tag, exe in names:
        for key, case in [("off", stop), ("on", live)]:
            args = mode if exe in (RUST, MPI) else []
            if exe == MPI:
                args = [*mode, "--rank-output"]
            d = invoke(tag+"_"+key, exe, *args, "-f", "case.inp", "-s", "123", "-m", pair,
                       "-c", "centers.csv", inputs={"case.inp": case, "centers.csv": "A,-5,0,0\nR,5,0,0\n"}) / "DATA"
            files = inventory(d)
            print("OUTPUT", tag, key, json.dumps(files, sort_keys=True))
            if exe in (RUST, MPI):
                assert (d / "restart.rsdat").stat().st_size
                assert files["copy_numbers_time.dat"] == ([0,10] if key=="off" else [0,3,6,9,10])
                assert files["transition_matrix_time.dat"] == ([0] if key=="off" else [0,3,6,9,10])
                if key == "off":
                    assert not (d / "trajectory.xyz").exists()
                    assert not (d / "PDB").exists() and not (d / "COMPLEXES").exists()
                else:
                    assert files["trajectory.xyz"] == [0,4,8,10]
                    assert sorted(int(p.stem) for p in (d/"PDB").glob("*.pdb")) == [0,3,6,9,10]
                    assert sorted(int(p.stem) for p in (d/"COMPLEXES").glob("*.json")) == [4,8,10]
            else:
                assert (d / "restart.json").stat().st_size
    for key in ["off", "on"]:
        identical([CASES/(tag+"_"+key)/"DATA/restart.rsdat" for tag in ("rust","workers")], key + " native")
    d = invoke("domains_off", MPI, *mode, "--distributed", "2x1x1", "--rank-output", "-s","123",
               "-f","case.inp","-m",pair,"-c","centers.csv",
               inputs={"case.inp": stop, "centers.csv":"A,-5,0,0\nR,5,0,0\n"})/"DATA"
    print("DOMAIN", sorted(p.name for p in d.iterdir()))
    assert not list(d.glob("particles-*.tsv")) and not (d/"PDB").exists()
    assert (d/"restart-10").is_dir()
    for r in (0,1):
        assert ticks(d/"DATA"/("copy_numbers_time_%d.dat"%r),"counts") == [0,10]


def states():
    root = TEST / "point_types"
    stateful = (root / "mixed.inp").read_text().replace("start parameters", "start parameters\n"+hflag)
    inputs = {"case.inp": stateful}
    args = ["-f","case.inp","-m",root,"-s","123","-c",root/"mixed.txt"]
    a = invoke("full", RUST, *mode,*args,inputs=inputs)/"DATA"
    b = invoke("workers", MPI, *mode,"--rank-output",*args,inputs=inputs)/"DATA"
    c = invoke("prefix", RUST, *mode,*args,"--until","7",inputs=inputs)/"DATA"
    d = invoke("suffix", RUST,*mode, "-f","case.inp","-m",root,"-r",c/"restart.rsdat",inputs=inputs)/"DATA"
    identical([p/"restart.rsdat" for p in (a,b,d)], "state continuation")
    identical([p/hist for p in (a,b)], "state histograms")
    frames = bins(a/hist)
    assert frames == bins(c/hist)[:-1] + bins(d/hist)
    assert any(any(len(key)>1 for key in f) for f in frames), "no complexes"
    ranks = [b/"DATA"/("histogram_complexes_time_%d.dat"%r) for r in (0,1)]
    merged = RUN / "combined.dat"
    with merged.open("wb") as out:
        subprocess.run([DATA,"histogram",*ranks],stdout=out,check=True)
    assert bins(merged) == frames
    print("MATCH populated state frames",len(frames), "initial",sorted(frames[0].items()))
    # An add schedule can turn on the flag without changing the native identity.
    plain = {"case.inp": stateful.replace(hflag, "")}
    before = invoke("plain", RUST, *mode,*args,"--until","7",inputs=plain)/"DATA"
    schedule = "start parameters\n"+hflag+"\nend parameters\n"
    after = invoke("scheduled", RUST,*mode, "-f","case.inp","-m",root,"-r",before/"restart.rsdat",
                   "-a","schedule.inp",inputs={**plain,"schedule.inp":schedule})/"DATA"
    assert bins(after/hist) == bins(d/hist)
    assert "~" not in (before/hist).read_text()
    print("MATCH schedule enabled",len(bins(after/hist)),"frames")
    domains = invoke("domains",MPI,*mode,"--distributed","2x1x1","--rank-output",*args,inputs=inputs)/"DATA"
    shards=[bins(domains/"DATA"/("histogram_complexes_time_%d.dat"%r)) for r in (0,1)]
    assert shards[0][0]+shards[1][0]==frames[0]
    for frame in map(sum_pairs,*shards):
        assert sum(int(k)*n for group,n in frame.items() for _,k in group)==8
    print("MATCH independent domains",len(shards[0]),"frames conserve eight particles")


def sum_pairs(a,b):
    return a+b


def official():
    model = (sample / "uni_state_rev.inp").read_text()
    probe = subprocess.run([RUST, *mode, "-f", sample/"uni_state_rev.inp", "--check"],
                           cwd=CASES, capture_output=True, text=True)
    print("OFFICIAL_LOAD", probe.returncode, probe.stdout[:250], probe.stderr[:400])
    case = model.replace("nItr = 20000", "nItr = 5\n"+hflag)
    args = ["-f", "case.inp", "-m", sample, "-s", "123"]
    d = invoke("official_cpp",CPP,*args,inputs={"case.inp":case})/"DATA"
    first = bins(d/hist)[0]
    print("REFERENCE multi-site first",sorted(first.items()))
    if probe.returncode:
        raise AssertionError(probe.stderr)
    d = invoke("official_rust",RUST,*mode,*args,inputs={"case.inp":case})/"DATA"
    assert bins(d/hist)[0] == first and any("tag~" in label for key in first for label,_ in key)
    print("MATCH official initial multi-site census")


if __name__ == "__main__":
    failures=[]
    for action in [schedules,states,official]:
        try:
            action()
        except Exception as e:
            import traceback
            traceback.print_exc()
            failures.append((action.__name__,str(e)[:240]))
    assert not failures,failures
    print("PASS output checks")
