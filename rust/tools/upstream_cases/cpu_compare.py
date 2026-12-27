"""Measure only changes between the pilot and the optimized Rust solver."""
import csv
import os
import statistics
import time

from cpu_review import RUN, cpu, digest, engines, inputs, seed, validate, workloads
from cpu_profile import files
from runner import invoke

programs = {"before": engines["old"][0], "after": engines["rust"][0]}
print("Before", os.environ["BASE_REV"], "After", os.environ["REVISION"])
for tag, program in programs.items():
    print(tag, digest(program.read_bytes()))

with (RUN/"cpu.tsv").open("w") as f, (RUN/"agreement.tsv").open("w") as g:
    rows = csv.writer(f, delimiter="\t", lineterminator="\n")
    rows.writerow(["case","steps","block","order","engine","cpu","nanoseconds"])
    same = csv.writer(g, delimiter="\t", lineterminator="\n")
    same.writerow(["case","path","matched_sha256"])
    for case, (path,steps) in workloads.items():
        data = inputs(path,steps)
        for k,v in data.items():
            print("INPUT", case,k,digest(v))
        reference = None
        times = {tag:[] for tag in programs}
        for block in range(4):
            order = list(programs)
            if block % 2 == 0:
                order.reverse()
            for i,tag in enumerate(order):
                assert os.sched_getaffinity(0)=={cpu}
                start = time.monotonic_ns()
                wd = invoke(f"{case}_{block}_{tag}",programs[tag],"--nerdss-1.4","-f","model.inp",
                            "-s",seed,inputs=data,timeout=180)
                ns = time.monotonic_ns()-start
                rows.writerow([case,steps,block,i,tag,cpu,ns])
                f.flush()
                if block:
                    times[tag].append(ns/1e9)
                validate(case,wd,steps,"rust")
                actual = files(wd/"DATA")
                if reference is None:
                    reference = actual
                assert actual and actual==reference, (case,block,tag,sorted(
                    str(k) for k in set(actual)|set(reference) if actual.get(k)!=reference.get(k)))
        for k,v in reference.items():
            same.writerow([case,k,v])
        g.flush()
        before,after = [statistics.median(times[tag]) for tag in programs]
        print("MATCH",case,len(reference),"files across eight runs")
        print("RESULT",case,"median seconds before",before,"after",after,"ratio",before/after)
print("PASS optimizations preserve all pilot outputs")
