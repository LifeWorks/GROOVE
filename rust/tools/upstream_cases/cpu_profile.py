"""Compare the phase-instrumented solver with the unmodified pilot outputs."""
import csv
import os
from pathlib import Path
import re
import sys
import time

from cpu_review import RUN, cpu, digest, engines, inputs, seed, validate, workloads
from runner import invoke


def files(folder):
    return {p.relative_to(folder):digest(p.read_bytes()) for p in sorted(folder.rglob("*")) if p.is_file()}


def run():
    pilot = RUN.parent / (os.environ["PILOT"] + ".bcm11")
    with (RUN/"profile.tsv").open("w") as f, (RUN/"agreement.tsv").open("w") as g:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        out.writerow(["case","phase","calls","nanoseconds","fraction_of_step"])
        agreement = csv.writer(g, delimiter="\t", lineterminator="\n")
        agreement.writerow(["case","pilot","path","matched_sha256"])
        for case,(path,steps) in workloads.items():
            reference = pilot/"cases"/f"{case}_rust_1"
            data = inputs(path,steps)
            assert all((reference/k).read_bytes()==v for k,v in data.items())
            assert os.sched_getaffinity(0)=={cpu}
            start = time.monotonic_ns()
            wd = invoke(case,*engines["rust"],"-f","model.inp","-s",seed,inputs=data,timeout=180)
            duration = time.monotonic_ns()-start
            validate(case,wd,steps,"rust")
            stats = {k:(int(c),int(ns)) for k,c,ns in re.findall(
                r"^PHASE (\S+) (\d+) (\d+)$",(wd/"run.log").read_text(),re.M)}
            calls,total=stats["step"]
            assert calls==steps and 0<total<duration, (case,stats)
            for k,(c,ns) in sorted(stats.items()):
                out.writerow([case,k,c,ns,f"{ns/total:.6f}"])
            out.writerow([case,"process",1,duration,"-"])
            f.flush()
            expected=files(reference/"DATA")
            actual=files(wd/"DATA")
            assert expected and actual==expected, (case,sorted(str(k) for k in set(expected)|set(actual)
                                                   if expected.get(k)!=actual.get(k)))
            for k,value in expected.items():
                agreement.writerow([case,pilot.name,k,value])
            print("MATCH",case,"all",len(actual),"data files",steps,"steps",cpu,"CPU")
            g.flush()


if __name__=="__main__":
    if sys.argv[1:]==["instrument"]:
        sys.path.insert(0, str(Path("rust/pbs").resolve()))
        import cpu_stages
        cpu_stages.src = Path("rust/src")
        cpu_stages.instrument()
    else:
        run()
