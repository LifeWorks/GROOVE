"""Replay both kinds of soluble contact checkpoints with the original five readers."""
import csv
from itertools import groupby
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tarfile
from tempfile import TemporaryDirectory

from point_contact_exchange import BASE, RUN, cut, digest, distance, run

CONTROL = Path(sys.argv[2])
PROGRAMS = ("cpp", "sphere-cpp", "counted", "sphere-counted", "sphere-geometry")
HEADER = ("case variant program writer step status frames state pose label rng "
          "max_error first_state first_pose first_label first_rng").split()


def replay(exe, root, source, originals, name, writer, t):
    result = [*name,writer,t]
    with TemporaryDirectory(dir=root) as temp:
        folder = Path(temp)
        for filename, dest in [(f"restart{t}.dat","restart.dat"),(f"rng_state{t}","rng_state")]:
            shutil.copy(source/filename, folder/dest)
        p = subprocess.run([exe, "-r", "restart.dat", "-s", name[0].split("-")[-1]],
                           cwd=folder, capture_output=True, timeout=30)
        if p.returncode:
            print(*result, "exit", p.returncode, p.stderr.decode(errors="replace")[-120:])
            return result+[p.returncode]+["-"]*10, False
        first = [None]*4
        equal = [0]*4
        peak = 0.
        for step in range(t+1,11):
            path = folder/"RESTARTS"
            raw = (path/f"restart{step}.dat").read_bytes()
            assert int(re.search(rb"currItr\s*=\s*(\d+)", raw)[1]) == step
            a,b = originals[step],cut(path,step)
            peak = max(peak,distance(a,b))
            for j in range(4):
                if a[j] == b[j]:
                    equal[j] += 1
                elif first[j] is None:
                    first[j] = step
        ok = name[1] == "nominal" or (equal[0] == equal[2] == equal[3] == 10-t and peak <= 1.e-10)
        return result+[0,10-t,*equal,peak,*(v or "-" for v in first)],ok


def main():
    with (BASE/"archive.tsv").open() as f:
        records = list(csv.DictReader(f,delimiter="\t"))
    with tarfile.open(BASE/"serial.tar.gz") as tar, TemporaryDirectory(dir="/tmp") as tmp, \
            (RUN/"return.tsv").open("w") as f:
        root = Path(tmp)
        out = csv.writer(f,delimiter="\t",lineterminator="\n")
        out.writerow(HEADER)
        readers = {}
        for app in PROGRAMS:
            readers[app] = root/app
            shutil.copy(CONTROL/app, readers[app])
            assert digest(CONTROL/app) == digest(readers[app])
        errors = 0
        for name, group in groupby(records,key=lambda r:(r["case"],r["variant"],r["program"])):
            case,variant,program = name
            src = root/case/variant
            src.mkdir(parents=True)
            rows = list(group)
            assert [int(r["step"]) for r in rows] == list(range(1,11))
            for file in ("parms.inp","initial.txt","A.mol","B.mol"):
                (src/file).write_bytes(tar.extractfile(f"{case}/{variant}/{file}").read())
            for row in rows:
                t = row["step"]
                for key,file in [("text",f"restart{t}.dat"),("gsl",f"rng_state{t}")]:
                    (src/file).write_bytes(tar.extractfile(f"{case}/{variant}/{file}").read())
                    assert digest(src/file) == row[key]
            full = run(src,src/"direct",10,["-s",case.split("-")[-1],"-c","initial.txt"])
            for writer,source in [("cpp",src),("rust",full/"RESTARTS")]:
                original = {i:cut(source,i) for i in range(1,11)}
                for t in range(1,10):
                    result,ok = replay(readers[program],root,source,original,name,writer,t)
                    out.writerow(result)
                    errors += not ok
                f.flush()
                print(case,variant,writer,"cumulative failures",errors)
        assert not errors, errors


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main()
