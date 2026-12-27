"""One-core wall times. A pilot uses the same workloads as the final comparison."""
import csv
import hashlib
import math
import os
import re
import statistics
import subprocess
import time
from runner import RUN, CPP, CASES

workloads = {
    "planar": ("sample_inputs/VALIDATE_SUITE/bimolecular_reversible/rev_2D/parms2D.inp", 2000),
    "sphere": ("sample_inputs/gagsphere/parms.inp", 1000),
    "catalyst": ("benchmarks/nerdss_optimized/regression/bimol_state_change_rates/parms.inp", 12000),
}
engines = {
    "cpp": [CPP],
    "rust": [RUN / "cargo/release/nerdss-rs", "--nerdss-1.4"],
    "old": [RUN / "old/release/nerdss-rs"],
}
cpu = min(os.sched_getaffinity(0))
os.sched_setaffinity(0, {cpu})
final = os.environ.get("MEASURE") == "1"
print("Pinned core",cpu,"repeated",final)
seed = "20260810"

def digest(data):
    return hashlib.sha256(data).hexdigest()

def inputs(path, steps):
    path = RUN/"upstream"/path
    text = path.read_text()
    assert re.search(r"(?mi)^\s*timestep\s*=\s*0\.1\b",text)
    for key,value in [("nItr",steps+1),("timeWrite",steps//10),("trajWrite",1000000),
                      ("pdbWrite",1000000),("restartWrite",1000000),("checkPoint",1000000)]:
        field = f"    {key} = {value}"
        text, n = re.subn(r"(?im)^[ \t]*"+key+r"[ \t]*=.*$",field,text)
        assert n <= 1
        if n == 0:
            assert text.count("end parameters")==1
            text = text.replace("end parameters",field+"\nend parameters")
    return {"model.inp":text.encode(),**{p.name:p.read_bytes() for p in sorted(path.parent.glob("*.mol"))}}

def validate(case, folder, steps, tag):
    data=folder/"DATA"
    raw=(data/"copy_numbers_time.dat").read_bytes()
    header,*rows=list(csv.reader(raw.decode().splitlines()))
    if len(rows)==12:
        assert tag=="cpp" and rows[-2]==rows[-1], (folder,rows[-2:])
        print("MATCH duplicate scheduled endpoint",case,rows[-1])
    else:
        assert len(rows)==11, (folder,len(rows))
    for index,row in enumerate(rows):
        assert len(row)==len(header)
        assert abs(float(row[0])-min(index,10)*(steps//10)*1e-7) < 1e-12, row
        values=list(map(int,row[1:]))
        assert min(values)>=0
        if case=="catalyst":
            k,kd,x,y,kk=values
            assert k==100 and kd+2*kk==100 and x+y==200
        elif case=="planar":
            a,r,ar=values
            assert a+ar==r+ar==800
        else:
            lipid,homo,mem,rna,het1,het2,ads,hh,h12,rr=values
            assert lipid+ads==500 and mem+ads==200
            assert homo+2*hh==rna+2*rr==het1+h12==het2+h12==200
    final=(data/"final_coords.xyz").read_bytes()
    lines=final.splitlines()
    assert int(lines[0])==len(lines)-2>0
    assert all(math.isfinite(float(v)) for row in lines[2:] for v in row.split()[1:])
    return [digest(raw),digest(final)],len(rows),rows[-1]

def main():
    with (RUN/"cpu.tsv").open("w") as f, (RUN/"input-hashes.tsv").open("w") as g, (RUN/"summary.tsv").open("w") as h:
        out=csv.writer(f,delimiter="\t",lineterminator="\n")
        out.writerow("case steps block order engine cpu exit wall_ns counts_sha256 final_sha256 raw_frames final_row".split())
        check=csv.writer(g,delimiter="\t",lineterminator="\n")
        check.writerow(["group","file","sha256"])
        summary=csv.writer(h,delimiter="\t",lineterminator="\n")
        summary.writerow("case engine steps runs min_s median_s max_s cpp_over_engine".split())
        for tag,cmd in engines.items():
            check.writerow(["engine",tag,digest(cmd[0].read_bytes())])
        for case,(path,steps) in workloads.items():
            files=inputs(path,steps)
            for name,data in files.items():
                check.writerow([case,name,digest(data)])
            # The centered facilitator is new in 0.2.0 (#603).
            selected=list(engines)[:2 if case=="catalyst" else 3]
            timings={tag:[] for tag in selected}
            stamps={}
            for block in (range(4) if final else [1]):
                shift=max(0,block-1)%len(selected)
                for pos,tag in enumerate(selected[shift:]+selected[:shift]):
                    wd=CASES/f"{case}_{tag}_{block}"
                    wd.mkdir()
                    for name,data in files.items():
                        (wd/name).write_bytes(data)
                    cmd=[*engines[tag],"-f","model.inp","-s",seed]
                    (wd/"command.txt").write_text("\n".join(map(str,cmd))+"\n")
                    assert os.sched_getaffinity(0)=={cpu}
                    with (wd/"run.log").open("wb") as log:
                        start=time.monotonic_ns()
                        result=subprocess.run(cmd,cwd=wd,stdout=log,stderr=log,timeout=180)
                        elapsed=time.monotonic_ns()-start
                    print("RUN",case,block,tag,result.returncode,elapsed/1e9)
                    if result.returncode:
                        raise AssertionError((wd,(wd/"run.log").read_text(errors="replace")[-650:]))
                    hashes,frames,last=validate(case,wd,steps,tag)
                    assert stamps.setdefault(tag,hashes)==hashes,(case,tag,block)
                    if block>0:
                        timings[tag].append(elapsed/1e9)
                    out.writerow([case,steps,block,pos,tag,cpu,result.returncode,elapsed,*hashes,frames,",".join(last)])
                    f.flush()
            for tag,times in timings.items():
                typical=statistics.median(times)
                ratio=statistics.median(timings["cpp"])/typical
                summary.writerow([case,tag,steps,len(times),min(times),typical,max(times),ratio])
                print("RESULT",case,tag,typical,ratio)
            h.flush()
    print("PASS representative CPU times and repeatability")

if __name__=="__main__":
    main()
