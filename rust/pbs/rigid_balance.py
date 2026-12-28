"""Measure diagonal rigid load and verify conditional halos and checkpoint recovery."""
from collections import Counter
import csv
import math
import os
from pathlib import Path
import shutil
import socket
from statistics import mean
import subprocess
import sys

import domain_assemblies as reader

root = Path(sys.argv[1])
folder = root/"diagonal"
bin_dir = root/"cargo/release"
reader.data = bin_dir/"nerdss-data"
count, stop = 512, 12
fields = ("case shape threads start step rank particles complexes bonds regions associations "
          "cross releases migrated migrated_linked replays before after rounds bytes flags "
          "step_ns communication_ns wait_ns partition_ns").split()
samples = []
traffic = []
profiles = []


def prepare():
    folder.mkdir()
    shutil.copy("sample_inputs/VALIDATE_SUITE/homoTrimer/A.mol", folder)
    text = Path("rust/tests/fixtures/sites/homoTrimer-cycle.inp").read_text()
    for old,new in [("nItr = 11","nItr = 13"), ("A : 2","A : 512"),
                    ("321.47, 321.47, 321.47","1920, 1920, 960"),
                    ("restartWrite = 10","restartWrite = 1"),
                    ("transitionWrite = 10","transitionWrite = 1\n    assocDissocWrite = true")]:
        assert text.count(old) == 1
        text = text.replace(old,new)
    (folder/"model.inp").write_text(text)
    lines = []
    for i in range(16):
        for j in range(16):
            y, z = -840+48*i, -360+48*j
            for x in (y-2.5,y+2.5):
                k = len(lines)+1
                lines.append(f"ATOM  {k:5} COM    A {k:5}    {x:8.3f}{y:8.3f}{z:8.3f}\n")
    assert len(lines) == count
    (folder/"coords").write_text("".join(lines))


def launch(label, shape, threads, method, start=0):
    dest = folder/label
    n = math.prod(map(int, shape.split("x")))
    assert n*threads <= 8
    exe = bin_dir/("nerdss-rs-hybrid" if threads == 2 else "nerdss-rs-mpi")
    command = ["mpiexec", "--host", socket.gethostname()+":8", "-np", str(n),
               "--map-by", f"slot:PE={threads}", "--bind-to", "core", "--report-bindings",
               "--mca", "pml", "ob1", "--mca", "btl", "self," + os.environ.get("GROOVE_OMPI_SHM", "vader"), "-x", "RAYON_NUM_THREADS",
               "-x", "NERDSS_MPI_PROFILE", "--output-filename", root/(label+"-log"),
               exe, "-f", folder/"model.inp", "--out", dest, "--distributed", shape,
               "--rank-output", "--profile-exchange"]
    if start:
        command += ["-r", folder/"conditional"/f"restart-{start}"/"manifest"]
    else:
        command += ["-s", "123", "-c", folder/"coords"]
    if method:
        command += [method,"2"]
    print(label, shape, threads, method, start)
    with (root/(label+".log")).open("w") as stream:
        subprocess.run(command, check=True, timeout=180, stdout=stream, stderr=stream,
                       env=dict(os.environ, RAYON_NUM_THREADS=str(threads)))
    data = reader.validate(dest, n, start, stop)
    keys = ["domains", "changes", "counts", "histogram", "cif", "transitions"]
    samples.append([label, shape, threads, start, *(reader.digest(data[k]) for k in keys)])
    observations = {t: Counter() for t in range(start,stop+1)}
    owners = {t:{} for t in observations}
    loads = {}
    for rank in range(n):
        key = [label, shape, threads, start]
        for row in reader.table(dest/f"particles-{rank}.tsv"):
            step, i = int(row["step"]), int(row["id"])
            assert i not in owners[step]
            owners[step][i] = (rank, int(row["complex"]))
        events, flow, cost = [reader.table(dest/f"{k}-{rank}.tsv")
                              for k in ("events","traffic","exchange")]
        assert len(events) == len(flow)+1 == len(cost)+1 == stop-start+1
        totals = Counter()
        for t, raw in enumerate(events,start):
            event = {k:int(v) for k,v in raw.items()}
            assert event.pop("step") == t
            observations[t].update(event)
            if t == start:
                continue
            a = {k:int(v) for k,v in flow[t-start-1].items()}
            b = {k:int(v) for k,v in cost[t-start-1].items()}
            assert a["step"] == b["step"] == t
            assert a["after"] == event["particles"]
            assert (a["partition_ns"] > 0) == bool(method and t%2 == 0)
            assert b["allgather_calls"] == 2*a["flags"] and b["alltoall_calls"] == 2*a["rounds"]
            totals.update(b)
            loads.setdefault(t,[]).append((a["before"],a["after"]))
            joined = {**event, **a, **b}
            traffic.append(key + [t, rank] + [joined[k] for k in fields[6:]])
        err = (root/(label+"-log")/"1"/f"rank.{rank}"/"stderr").read_text()
        calls = {}
        for line in err.splitlines():
            if line.startswith("collective_profile "):
                _, pid, family, amount, ns = line.split()
                assert int(pid) == rank and family not in calls
                calls[family] = int(amount)
                profiles.append(key + [rank, family, amount, ns])
        assert set(calls) == {"broadcast", "scatter", "gather", "allgather", "alltoall"}
        runs = stop//2-start//2 if method else 0
        axes = sum(int(v)>1 for v in shape.split("x"))
        levels = axes if method == "--rebalance-hierarchical" and axes > 1 else 0
        steps = stop-start
        # #398. All fresh ranks agree on the startup settings in one
        # length and one payload exchange. Manifest restarts skip both.
        expected = dict(scatter=0, gather=0, broadcast=steps,
                        alltoall=totals["alltoall_calls"]+(4 if start else 2)+2*runs*(1+levels),
                        allgather=totals["allgather_calls"]+(2 if start else 4)+2*steps+2*runs*max(1,levels))
        assert calls == expected, (label, rank, calls, expected)
    bonds = observations[start]["bonds"]
    for t, row in observations.items():
        assert set(owners[t]) == set(range(count)) and row["particles"] == count
        assert all(owners[t][owner] == (rank,owner) for rank,owner in owners[t].values())
        bonds += row["associations"]-row["releases"]
        assert bonds == row["bonds"]
        if t > start:
            assert sum(x for x,y in loads[t]) == sum(y for x,y in loads[t]) == count
            manifest = (dest/f"restart-{t}/manifest").read_text().splitlines()
            assert len(manifest) == n+1 and manifest[0].split()[-1] == str(n)
    return data, owners, loads, observations


def write(name,header,rows):
    with (root/name).open("w") as stream:
        writer = csv.writer(stream, delimiter="\t", lineterminator="\n")
        writer.writerow(header)
        writer.writerows(rows)


def physical(rows, start):
    return [(t,r["complexes"],r["bonds"],r["associations"],r["releases"],r["regions"])
            for t,r in rows.items() if t>start]


def check():
    prepare()
    marginal, cuts = "--rebalance","--rebalance-hierarchical"
    xy = "2x2x1"
    base, _, _, events = launch("one", "1x1x1", 1, None)
    assert sum(e["releases"] for e in events.values()) > 0
    full, peaks = {}, {}
    for tag, grid, threads, method in [("fixed",xy,1,None), ("marginal",xy,1,marginal),
            ("conditional",xy,1,cuts), ("hybrid",xy,2,cuts), ("octants","2x2x2",1,cuts)]:
        merged, owners, loads, observed = launch(tag,grid,threads,method)
        assert merged == base, (tag, [k for k in base if merged.get(k) != base[k]])
        assert physical(observed, 0) == physical(events, 0)
        full[tag] = owners
        peaks[tag] = [max(y for x,y in loads[t]) for t in range(2,stop+1,2)]
        print("peaks",tag,peaks[tag])
    assert {r for r,_ in full["fixed"][0].values()} == {0}
    for control in ("fixed","marginal"):
        assert peaks["conditional"][0] < peaks[control][0]
        assert mean(peaks["conditional"]) < mean(peaks[control])
    for start in range(2,stop,2):
        shifted = [(i,c) for i,(rank,c) in full["conditional"][start].items()
                   if c != i and full["fixed"][start][i][0] != rank]
        if shifted:
            break
    assert shifted
    print("resume", start, "moved linked members", len(shifted))
    tail = None
    for label, grid, threads in [("single","1x1x1",1), ("same",xy,1),
                                 ("changed","1x2x1",2), ("more","2x2x2",1)]:
        merged, _, _, observed = launch(label,grid,threads,None if label=="single" else cuts,start)
        assert physical(observed,start) == physical(events,start)
        assert merged["domains"] == [s for s in base["domains"] if int(s.split()[0])>=start]
        assert merged["changes"] == [s for s in base["changes"] if int(s.split(",")[0][4:])>start]
        assert merged["cif"] == base["cif"]
        if tail:
            assert merged == tail, label
        tail = merged
    write("digests.tsv","case shape threads start poses changes counts histogram cif transitions".split(),samples)
    write("traffic.tsv",fields,traffic)
    write("calls.tsv","case shape threads start rank family calls elapsed_ns".split(),profiles)
    print("Verified",len(samples),"segments",len(traffic),"rank steps",len(profiles),"profiles")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    check()
