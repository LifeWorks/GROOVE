"""One-core wall times. A pilot uses the same workloads as the final comparison."""
import csv
import hashlib
import math
import os
import re
import resource
import signal
import statistics
import subprocess
import time
from pathlib import Path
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

def timed(label, command, data):
    """Block on exit. POSIX Popen.wait(timeout=...) polls at up to 50 ms."""
    wd = CASES/label
    wd.mkdir()
    for name,content in data.items():
        (wd/name).write_bytes(content)
    (wd/"command.txt").write_text("\n".join(map(str,command))+"\n")
    assert os.sched_getaffinity(0)=={cpu}

    def expired(signum, frame):
        raise subprocess.TimeoutExpired(command,180)

    with (wd/"run.log").open("wb") as log:
        previous = signal.signal(signal.SIGALRM,expired)
        try:
            signal.alarm(180)
            before = resource.getrusage(resource.RUSAGE_CHILDREN)
            start = time.monotonic_ns()
            result = subprocess.run(command,cwd=wd,stdout=log,stderr=log)
            ns = time.monotonic_ns()-start
            after = resource.getrusage(resource.RUSAGE_CHILDREN)
        finally:
            signal.alarm(0)
            signal.signal(signal.SIGALRM,previous)
    user_us = round(1e6*(after.ru_utime-before.ru_utime))
    sys_us = round(1e6*(after.ru_stime-before.ru_stime))
    print("RUN",label,result.returncode,ns/1e9,"CPU us",user_us,sys_us)
    if result.returncode:
        raise AssertionError((wd,(wd/"run.log").read_text(errors="replace")[-650:]))
    return wd,ns,user_us,sys_us


def replay():
    """Reuse the exact pilot and candidate executables after a driver-only fix."""
    expected = {}
    for var,tags in [("REPLAY",{"cpp":"cpp","rust":"rust","old":"old"}),("PILOT",{"rust":"prior"})]:
        folder = RUN.parent/(os.environ[var]+".bcm11")
        log = (folder/"job.log").read_text().splitlines()
        assert log[-1]=="exit=0" and log[1].endswith("case cpu_review")
        print("REUSE",folder.name,log[1])
        with (folder/"input-hashes.tsv").open() as f:
            manifest = {(r["group"],r["file"]):r["sha256"] for r in csv.DictReader(f,delimiter="\t")}
        for case,(path,steps) in workloads.items():
            for name,content in inputs(path,steps).items():
                assert digest(content)==manifest[case,name]
        for src,tag in tags.items():
            if src!="cpp":
                target = "old" if src=="old" else "cargo"
                engines[tag] = [folder/target/"release/nerdss-rs",*engines[src][1:]]
            assert digest(engines[tag][0].read_bytes())==manifest["engine",src]
        with (folder/"cpu.tsv").open() as f:
            for r in csv.DictReader(f,delimiter="\t"):
                if r["engine"] in tags:
                    key = (r["case"],tags[r["engine"]])
                    stamp = [r["counts_sha256"],r["final_sha256"]]
                    assert expected.setdefault(key,stamp)==stamp
    assert final and len(expected)==11
    return expected


class ReleaseCheck:
    """Check every 1.4-profile Rust build against archived release outputs."""

    def __init__(self):
        assert final and "REPLAY" not in os.environ
        engines["release"] = [*engines.pop("old"), "--nerdss-1.4"]
        print("Release", os.environ["RELEASE_REV"], "Candidate", os.environ["REVISION"])
        reports = Path("rust/reports")
        with (reports / "9adz/376277.input-hashes.tsv").open() as f:
            hashes = {(r["group"], r["file"]): r["sha256"] for r in csv.DictReader(f, delimiter="\t")}
        for tag, archived in [("cpp", "cpp"), ("release", "rust")]:
            assert digest(engines[tag][0].read_bytes()) == hashes["engine", archived]
        if "START_REV" in os.environ:
            print("Starting revision", os.environ["START_REV"])
            engines["initial"] = [RUN / "start/release/nerdss-rs", "--nerdss-1.4"]
            start_report = os.environ.get("START_REPORT", "9ael/376469")
            print("Starting measurement", start_report)
            with (reports / (start_report + ".input-hashes.tsv")).open() as f:
                previous = {(r["group"], r["file"]): r["sha256"]
                            for r in csv.DictReader(f, delimiter="\t")}
            assert digest(engines["initial"][0].read_bytes()) == previous["engine", "rust"]
        # After warmup, rotate each program through every position once.
        self.blocks = len(engines) + 1
        for case, (path, steps) in workloads.items():
            actual = {name: digest(data) for name, data in inputs(path, steps).items()}
            assert actual == {k: v for (group, k), v in hashes.items() if group == case}
        with (reports / "9adz/376277.cpu.tsv").open() as f:
            self.peer = {r["case"]: [r["counts_sha256"], r["final_sha256"]]
                         for r in csv.DictReader(f, delimiter="\t") if r["engine"] == "cpp"}
        self.expected = {case: {} for case in workloads}
        with (reports / "9adr/376254.agreement.tsv").open() as f:
            for r in csv.DictReader(f, delimiter="\t"):
                self.expected[r["case"]][r["path"]] = r["matched_sha256"]
        assert all(len(files) == 14 for files in self.expected.values())
        self.rows = []

    def verify(self, case, tag, block, wd, hashes):
        if tag == "cpp":
            assert hashes == self.peer[case], (case, tag, block)
            return
        data = wd / "DATA"
        actual = {str(p.relative_to(data)): digest(p.read_bytes())
                  for p in sorted(data.rglob("*")) if p.is_file()}
        expected = self.expected[case]
        assert actual == expected, (case, tag, block, sorted(
            k for k in set(actual) | set(expected) if actual.get(k) != expected.get(k)))
        self.rows.extend((case, tag, block, name, sha) for name, sha in actual.items())

    def write(self):
        assert len(self.rows) == 42 * (len(engines) - 1) * self.blocks
        with (RUN / "agreement.tsv").open("w") as f:
            rows = csv.writer(f, delimiter="\t", lineterminator="\n")
            rows.writerow(["case", "engine", "block", "path", "sha256"])
            rows.writerows(self.rows)
        print("MATCH all", len(self.rows), "Rust output checks and all upstream count and coordinate digests")


def main():
    release = ReleaseCheck() if "RELEASE_REV" in os.environ else None
    expected = replay() if "REPLAY" in os.environ else {}
    with (RUN/"cpu.tsv").open("w") as f, (RUN/"input-hashes.tsv").open("w") as g, (RUN/"summary.tsv").open("w") as h:
        out=csv.writer(f,delimiter="\t",lineterminator="\n")
        out.writerow("case steps block order engine cpu exit wall_ns counts_sha256 final_sha256 raw_frames final_row user_us sys_us".split())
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
            selected = list(engines) if release else list(engines)[:2 if case == "catalyst" else 3]
            timings={tag:[] for tag in selected}
            if expected:
                timings["prior"]=[]
            stamps={}
            for block in (range(release.blocks if release else 4) if final else [1]):
                shift=max(0,block-1)%len(selected)
                order=selected[shift:]+selected[:shift]
                if expected:
                    # Keep the original engine rotation and alternate which
                    # 1.4 Rust build runs first in the adjacent comparison.
                    order.insert(order.index("rust") + (block % 2 == 0),"prior")
                for pos,tag in enumerate(order):
                    cmd=[*engines[tag],"-f","model.inp","-s",seed]
                    wd,elapsed,user,system=timed(f"{case}_{tag}_{block}",cmd,files)
                    hashes,frames,last=validate(case,wd,steps,tag)
                    if release:
                        release.verify(case,tag,block,wd,hashes)
                    assert stamps.setdefault(tag,hashes)==hashes,(case,tag,block)
                    if expected:
                        assert hashes==expected[case,tag],(case,tag,hashes)
                    if block>0:
                        timings[tag].append(elapsed/1e9)
                    out.writerow([case,steps,block,pos,tag,cpu,0,elapsed,*hashes,frames,",".join(last),user,system])
                    f.flush()
            for tag,times in timings.items():
                typical=statistics.median(times)
                ratio=statistics.median(timings["cpp"])/typical
                summary.writerow([case,tag,steps,len(times),min(times),typical,max(times),ratio])
                print("RESULT",case,tag,typical,ratio)
            h.flush()
    if release:
        release.write()
    print("PASS representative CPU times and repeatability")

if __name__=="__main__":
    main()
