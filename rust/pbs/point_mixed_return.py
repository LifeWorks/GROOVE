"""Separate original reader drift from the effect of an immediate text rewrite."""
import csv
import itertools
from pathlib import Path
import re
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory
from point_mixed_exchange import MATCH, RUN, compare, frame, load
from point_contact_exchange import digest, incoming, run

CONTROL = Path(sys.argv[2])
FIELDS = ("case step reader writer pb1 bound exit frames state pose labels associations rng "
          "peak_error baseline_state baseline_pose baseline_labels baseline_associations baseline_rng "
          "baseline_error").split()


def metrics(result,ref):
    counts = [0]*len(MATCH)
    peak = 0.
    assert result.keys() == ref.keys()
    for t,actual in result.items():
        row,error = compare(actual,ref[t])
        peak = max(peak,error)
        for j,value in enumerate(row):
            counts[j] += value
    return [*counts,peak]


def read(app,root,src,case,t,writer,original,baseline,seed=None):
    suffix = "" if writer=="rewritten" else str(t)
    with TemporaryDirectory(dir=root) as tmp:
        folder = Path(tmp)
        for name in ("restart","rng_state"):
            ext = ".dat" if name=="restart" else ""
            shutil.copy(src/(name+suffix+ext),folder/(name+ext))
        text = (folder/"restart.dat").read_text()
        marker = int(" PB1 " in text)
        bonds = len(frame(folder)[0][1])//2
        result = subprocess.run([app,"-r","restart.dat","-s",case[-1] if seed is None else str(seed)],cwd=folder,
                                capture_output=True,timeout=30)
        row = [case,t,app.name,writer,marker,bonds,result.returncode]
        frames = {}
        if result.returncode!=0:
            print(case,t,writer,"exit",result.returncode)
            return row+[0]+["-"]*12,None,False
        for step in range(t+1,11):
            path = folder/"RESTARTS"
            raw = (path/f"restart{step}.dat").read_bytes()
            assert int(re.search(rb"currItr\s*=\s*(\d+)",raw)[1])==step
            frames[step] = frame(path,step)
        counts = metrics(frames,original)
        against = metrics(frames,baseline) if baseline else ["-"]*6
        ok = writer!="rewritten" or (baseline and all(n==len(frames) for n in against[:5]))
        return row+[len(frames)]+counts+against,frames,bool(ok)


def main():
    stage = sys.argv[3] if len(sys.argv)>3 else "9rg"
    cuts, excluded = {"9rg":("9rm",6),"9rq":("9rs",17),"9rw":("9ry",224)}[stage]
    with Path(f"rust/reports/{cuts}/exchange.tsv").open() as f:
        refused = {(r["case"],int(r["step"])):r["reason"] for r in csv.DictReader(f,delimiter="\t")
                   if r["read"]=="0" and int(r["step"])<10}
    assert len(refused)==excluded and all(t<10 for _,t in refused)
    if stage == "9rg":
        assert set(refused.values()) == {"nerdss-rs: overlapping free pair"}
    with TemporaryDirectory(dir="/tmp") as tmp,(RUN/"return.tsv").open("x") as out:
        root = Path(tmp)
        data = load(root,stage)
        table = csv.writer(out,delimiter="\t",lineterminator="\n")
        table.writerow(FIELDS)
        for name in ("cpp","sphere-cpp"):
            shutil.copy(CONTROL/name, root/name)
            assert digest(CONTROL/name)==digest(root/name)
        count = errors = skipped = 0
        for case,records in itertools.groupby(data,key=lambda r:r["case"]):
            src = root/case
            program, = {r["writer"] for r in records}
            full = run(src,src/"rust",10,["-s",case[-1],"-c","initial.txt"])/"RESTARTS"
            refs = {path:{i:frame(path,i) for i in range(1,11)} for path in [src,full]}
            for t in range(1,10):
                baseline = None
                for writer,path in [("cpp",src),("rust",full),("rewritten",src)]:
                    original = {i:refs[path][i] for i in range(t+1,11)}
                    if writer=="rewritten":
                        try:
                            path = run(src,src/f"rewritten-{t}",t,incoming(src,t))
                        except ValueError as exc:
                            assert (case,t) in refused and str(exc).endswith(refused[case,t])
                            table.writerow([case,t,program,writer,"-","-","refused",0]+["-"]*12)
                            skipped += 1
                            refused.pop((case,t))
                            continue
                        assert (case,t) not in refused and frame(path)==refs[src][t]
                    row,frames,ok = read(root/program,root,path,case,t,writer,original,baseline)
                    if writer=="cpp":
                        baseline = frames
                    table.writerow(row)
                    count += 1
                    if not ok:
                        errors += 1
                        if errors<=5:
                            print(row)
            out.flush()
            print(case,count,"returns",skipped,"refused",errors,"differences")
        assert count==1728-excluded and skipped==excluded and not refused
        assert not errors,errors


if __name__=="__main__":
    main()
