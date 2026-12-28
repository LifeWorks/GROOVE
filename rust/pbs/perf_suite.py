"""Run only in a PBS allocation. All timing and parity runs use this launcher."""
from collections import Counter
from functools import lru_cache
import csv
import hashlib
import os
from pathlib import Path
import shutil
import statistics
import subprocess
import time

from perf_models import ROOT, SRC, prepare, records, sha, verify_counts, verify_cpp
from perf_ucx import endpoint
from perf_plan import layouts, schedule

tools = SRC / "rust/pbs"
allocation = [row.split() for row in Path("allocation").read_text().splitlines()]
hosts = [h.split(".")[0] for n, h in allocation]
slots = int(allocation[0][0])
assert __debug__ and os.environ["PBS_JOBID"] and len(set(hosts)) == len(hosts)
assert all(int(n) == slots for n, h in allocation)
mode = os.environ["MODE"]
old, current = [Path(os.environ[k]).resolve() for k in ("OLD_ROOT", "PBS_ROOT")]
archive = {"ompi4": "377097", "ompi5": "377095", "mpich": "377098"}
seen, inputs, checked = {}, {}, set()


def table(name, header):
    stream = open(name+".tsv", "x", buffering=1)
    writer = csv.writer(stream, delimiter="\t", lineterminator="\n")
    writer.writerow(header.split())
    return writer.writerow


runs = table("runs", "id model particles steps build engine path hosts ranks workers rep wall_ns digest final")
ranks_tsv = table("ranks", "id rank host cpus launcher_ns init_ns solve_ns finalize_ns collective_ns payload headers")
detail = table("detail", "id rank type name count ns")
traffic = table("traffic", "id rank step_ns communication_ns pack_ns post_ns wait_ns unpack_ns rounds flags messages bytes load_max load_sum")
events = table("events", "id associations releases cross migrated_dimers dimers sha256")
fabrics = table("transports", "backend path version library route")
binaries = table("builds", "name backend job revision")
checksums = Path("executables.sha256").open("x", buffering=1)


@lru_cache(None)
def binary(name, backend):
    if name == "v031":
        base, job = old, archive[backend]
    else:
        base, job = current, os.environ[name.upper()+"_"+backend.upper()]
    assert job.isdecimal()
    root = base / (job+".bcm11")
    rev = (root / "revision").read_text().strip()
    assert (root / "backend").read_text().strip() == backend
    assert (root / "job.log").read_text().splitlines()[-1] == "exit=0"
    manifest = (root / "binaries.sha256").read_bytes()
    if name == "v031":
        assert rev == "9916c3515182ccf35b734e7fdd049a3ef34dfb15"
        assert manifest == (SRC / f"rust/reports/9agm/{job}.binaries.sha256").read_bytes()
    binaries([name, backend, job, rev])
    folder = root / "cargo/release"
    for line in manifest.decode().splitlines():
        digest, exe = line.split()
        assert sha(folder / exe) == digest
        print(digest, " ", folder / exe, file=checksums, sep="")
    return folder


@lru_cache(None)
def runtime(backend):
    env = dict(os.environ, BACKEND=backend)
    exports = "LD_LIBRARY_PATH PATH FI_PROVIDER MPICC OPAL_PREFIX GROOVE_OMPI_SHM PRTE_MCA_prte_tmpdir_base".split()
    for key in exports[2:]:
        env.pop(key, None)
    src = 'set -e; source "$0"; for k in "$@"; do printf "%s=%s\\n" "$k" "$'+'{!k-}"; done'
    data = subprocess.check_output(["bash", "-c", src, tools/"rsmpi_env.sh", *exports],
                                   text=True, env=env)
    env.update(dict(line.split("=", 1) for line in data.splitlines() if not line.endswith("=")))
    return env


def launcher(backend, path, nodes, ranks):
    assert ranks % nodes == 0 and 1 <= nodes <= len(hosts)
    ppn = ranks // nodes
    active = hosts[:nodes]
    if backend == "mpich":
        assert path == "ofi"
        how = ["-launcher", "fork"] if nodes == 1 else ["-launcher", "ssh", "-hosts", ",".join(active)]
        return ["mpiexec", *how, "-bind-to", "none", "-ppn", str(ppn), "-n", str(ranks)]
    affinity = [] if nodes == len(hosts) else ["--host", ",".join(f"{h}:{slots}" for h in active)]
    cmd = ["mpiexec", *affinity, "-n", str(ranks), "--map-by", f"ppr:{ppn}:node",
           "--bind-to", "none", "--mca", "pml", path]
    if path == "ob1":
        return cmd + ["--mca", "btl", "self,"+runtime(backend)["GROOVE_OMPI_SHM"]+(",tcp" if nodes>1 else "")]
    assert path == "ucx"
    return cmd + ["--mca", "pml_ucx_tls", "any", "--mca", "pml_ucx_devices", "any"]


def qualify(backend, path):
    if (backend, path) in checked:
        return
    checked.add((backend, path))
    if len(hosts) == 1:
        fabrics([backend, path, "-", "-", "local"])
        return
    env = runtime(backend).copy()
    cmd = launcher(backend, path, len(hosts), len(hosts))
    if path == "ucx":
        env["UCX_LOG_LEVEL"] = "info"
    elif path == "ob1":
        cmd += ["--mca", "btl_base_verbose", "50"]
    else:
        env["FI_LOG_LEVEL"] = "info"
    log = Path(f"probe-{backend}-{path}.log")
    with log.open("w") as out:
        subprocess.run(["timeout", "-k", "5s", "75s", *cmd, binary("v031", backend)/"examples/contract"],
                       stdin=subprocess.DEVNULL, stdout=out, stderr=out, env=env, check=True)
    text = log.read_text(errors="replace")
    if path == "ucx":
        route = endpoint(text)
    else:
        iface = os.environ["FI_TCP_IFACE"]
        assert (("btl:tcp: now connected" in text) if path == "ob1" else
                ("ofi_rxm:tcp:" in text and "iface name: "+iface in text)), log
        route = ("-", "-", "tcp/"+iface)
    fabrics([backend, path, *route])
    print("Verified network", backend, *route)


def cpus():
    probe = Path("pbs-cpus")
    cmd = launcher("ompi4", "ob1", len(hosts), len(hosts))
    subprocess.run(["timeout", "-k", "5s", "60s", *cmd, "python3", "-B", tools/"rsmpi_cpus.py", probe, str(slots)],
                   stdin=subprocess.DEVNULL, env=runtime("ompi4"), check=True)
    seats = {}
    topology = table("topology", "host cpu_model cpus sockets numa ports")
    models = set()
    for host in hosts:
        [file] = probe.glob(host+"-*")
        numbers = file.read_text().split()[:slots]
        assert len(set(numbers)) == slots, (host, numbers, slots)
        (probe / (host+".slots")).write_text(" ".join(numbers)+"\n")
        seats[host] = numbers
        row = (probe / (host+".topology")).read_text().strip().split("\t")
        assert len(row) == 6 and row[0] == host and row[2].split(",") == numbers
        topology(row)
        models.add(row[1])
    assert len(models) == 1, models
    print("Assigned cores", seats)
    return seats


def evidence(case, count, steps, ranks, dest, reader, run_id, cpp):
    if case != "D":
        final = verify_counts(case, dest, steps)
        files = {str(p.relative_to(dest)): sha(p) for p in sorted(dest.rglob("*")) if p.is_file()}
        assert files and (cpp or "restart.rsdat" in files)
        digest = hashlib.sha256(repr(files).encode()).hexdigest()
        (ROOT/"logs"/run_id/"files.sha256").write_text(
            "".join(f"{v}  {k}\n" for k, v in files.items()))
    else:
        data = subprocess.check_output([reader, "domains", "--ranks", str(ranks), dest])
        assert data
        digest = hashlib.sha256(data).hexdigest()
        totals = [Counter() for _ in range(steps+1)]
        for rank in range(ranks):
            series = list(records(dest / f"events-{rank}.tsv"))
            assert len(series) == steps+1
            for i, row in enumerate(series):
                assert i == int(row["step"])
                totals[i].update({k: int(v) for k, v in row.items()})
            stats = Counter()
            for family in ("traffic", "exchange"):
                rows = list(records(dest / f"{family}-{rank}.tsv"))
                assert len(rows) == steps
                for i, row in enumerate(rows, 1):
                    assert i == int(row["step"])
                    stats.update({k: int(v) for k, v in row.items()})
                    if family == "traffic":
                        stats["load_max"] = max(stats["load_max"], int(row["after"]))
            traffic([run_id, rank, *[stats[k] for k in (
                "step_ns communication_ns pack_ns post_ns wait_ns unpack_ns rounds flags messages bytes load_max after").split()]])
        prior = 0
        history = []
        for row in totals:
            prior += row["associations"] - row["releases"]
            assert row["particles"] == count and row["dimers"] == prior and 0 <= prior <= count//2
            history.append((prior, row["associations"], row["releases"]))
        signature = hashlib.sha256(repr(history).encode()).hexdigest()
        events([run_id, *[sum(row[k] for row in totals)
                for k in ("associations", "releases", "cross", "migrated_dimers")], prior, signature])
        final = signature
    if not cpp:
        key = (case, count, steps)
        assert (digest, final) == seen.setdefault(key, (digest, final)), (key, run_id, digest, final, seen[key])
    return digest, final


def run(case, count, steps, name, engine, path, nodes, ranks, threads, rep):
    rid = "-".join(map(str, (case, count, steps, name, engine, path, nodes, ranks, threads, rep)))
    log, dest = ROOT/"logs"/rid, ROOT/"results"/rid
    log.mkdir()
    local = engine in ("cpp", "serial", "rayon")
    assert ranks % nodes == 0 and ranks//nodes * threads <= slots
    backend = "ompi4" if local else engine.replace("rsmpi", "ompi")
    if local:
        assert ranks == nodes == 1
        env, cmd = dict(os.environ, GROOVE_LOCAL_RANK="0"), []
    else:
        qualify(backend, path)
        env, cmd = runtime(backend), launcher(backend, path, nodes, ranks)
    folder = binary(name, backend)
    model = prepare(case, count, steps)
    seed = "20260810" if case == "C" else "123"
    if engine == "cpp":
        dest.mkdir()
        exe = verify_cpp(case)
        print(sha(exe), " ", exe, file=checksums, sep="")
        for item in model.parent.iterdir():
            shutil.copyfile(item, dest/item.name)
        args = ["bash", "-c", 'cd "$1" && shift && exec "$@"', "cpp", dest, exe, "-f", model.name, "-s", seed]
        dest = dest / "DATA"
    else:
        suffix = {"serial": "", "rayon": "-rayon"}.get(engine)
        if not local:
            suffix = ("-rsmpi" + ("-hybrid" if threads>1 else "")) if not engine.startswith("ompi") else (
                "-hybrid" if threads>1 else "-mpi")
        options = (["--distributed", f"{ranks}x1x1", "--profile-exchange"] if case == "D" else
                   ["--nerdss-1.4"] if case == "C" else [] if local else
                   ["--local-contacts" if case == "B" else "--resident-motion"])
        args = [folder/("nerdss-rs"+suffix), *options, "-f", model, "-s", seed, "--out", dest]
    full = ["timeout", "-k", "10s", os.environ.get("RUN_LIMIT", "600s"), *cmd, "bash", tools/"rsmpi_rank.sh",
            str(threads), str(ranks//nodes), log, "env", "NERDSS_MPI_STARTUP=1", "NERDSS_MPI_BYTES=1",
            "NERDSS_PHASE_PROFILE=1", *args]
    (log/"args.txt").write_text("\n".join(map(str, full))+"\n")
    print("Start", rid, flush=True)
    with (log/"launcher.log").open("w") as stream:
        epoch = time.time_ns()
        start = time.monotonic_ns()
        rc = subprocess.run(full, stdin=subprocess.DEVNULL, stdout=stream, stderr=stream, env=env).returncode
        wall = time.monotonic_ns() - start
    (log/"status").write_text(f"{rc} {wall} {epoch}\n")
    if rc:
        for file in [log/"launcher.log", *sorted(log.glob("*.err"))[:3]]:
            print(file, file.read_text(errors="replace")[-900:])
        raise RuntimeError((rid, rc))
    for rank in range(ranks):
        n, host, mask, _ = (log/f"{rank}.place").read_text().split()
        host = host.split(".")[0]
        first = (rank % (ranks//nodes))*threads
        assert int(n)==rank and host == hosts[rank//(ranks//nodes)]
        assert mask.split(",")==plan[host][first:first+threads], (n, host, mask)
        meta = {}
        collectives, sizes = {}, {}
        for line in (log/f"{rank}.err").read_text(errors="replace").splitlines():
            if not line.startswith(("phase_profile ", "collective_profile ", "mpi_")):
                continue
            kind, index, *row = line.split()
            assert int(index) == rank
            if kind in ("phase_profile", "collective_profile"):
                op, calls, ns = row
                detail([rid,rank,kind,op,calls,ns])
                if kind == "collective_profile":
                    collectives[op] = int(ns)
                elif op == "application":
                    meta["app"] = int(ns)
            elif kind == "mpi_bytes":
                sizes[row[0]] = tuple(map(int,row[1:]))
            else:
                meta[kind] = list(map(int,row))
        ready, init = (0,0) if local else meta["mpi_startup"]
        solve = meta.get("app","") if local else meta["mpi_solve"][0]
        end = meta.get("mpi_finalize",[""])[0]
        if not local:
            assert len(collectives) == 5
            if name != "v031":
                assert len(sizes) == 5 and end and meta["app"] > 0
        ranks_tsv([rid,rank,host,mask,ready-epoch-init if not local and rank==0 else "", init, solve, end,
                   sum(collectives.values()), *([sum(a) for a in zip(*sizes.values())] if sizes else ["-","-"])])
    digest, final = evidence(case,count,steps,ranks,dest,folder/"nerdss-data",rid,engine=="cpp")
    runs([rid,case,count,steps,name,engine,path,nodes,ranks,threads,rep,wall,digest,final])
    print("PASS",rid,round(wall/1e9,4),final)


def pilot():
    for case, n, steps in (("A",65536,256), ("B",2000,600), ("D",8192,24)):
        if case != "D":
            run(case,n,steps,"v031","serial","local",1,1,1,0)
            run(case,n,steps,"audit","serial","local",1,1,1,0)
        if case == "B":
            run(case,n,steps,"v031","cpp","local",1,1,1,0)
        for engine,nodes,ranks,threads,path in [
                ("ompi4",1,1,1,"ob1"), ("ompi4",1,8,1,"ob1"),
                ("ompi4",2,8,1,"ob1"), ("rsmpi4",2,4,2,"ucx")]:
            run(case,n,steps,"audit",engine,path,nodes,ranks,threads,0)


def paired_change(name):
    # Diagnostics reuse the pilot size. The serial replay is an output oracle.
    if name == "o1":
        case, count, steps, before, path = "B", 2000, 600, "audit", "ob1"
        run(case, count, steps, "v031", "serial", "local", 1, 1, 1, 0)
    elif name == "o2":
        case, count, steps, before, path = "D", 8192, 24, "o1", "ucx"
    else:
        assert name == "o3"
        case, count, steps, before, path = "D", 8192, 480, "o2", "ob1"
    for rep in range(4):
        order = [before, name] if rep % 2 == 0 else [name, before]
        for build in order:
            run(case, count, steps, build, "ompi4", path, 2, 16 if name == "o3" else 8, 1, rep)


if __name__ == "__main__":
    plan = cpus()
    if mode == "pilot":
        pilot()
    elif mode in ("o1", "o2", "o3"):
        paired_change(mode)
    else:
        rows = layouts(mode, os.environ.get("PATH_KIND", "ob1"),
                       os.environ.get("MPI_KIND", "ompi4"), len(hosts))
        manifest = table("plan", "model particles steps build engine path hosts ranks workers rep")
        for row in schedule(rows):
            manifest(row)
            _, _, _, name, engine, path, nodes, ranks, threads, _ = row
            assert nodes <= len(hosts) and ranks % nodes == 0 and ranks//nodes * threads <= slots
            backend = "ompi4" if path == "local" else engine.replace("rsmpi", "ompi")
            binary(name, backend)
            if path != "local":
                qualify(backend, path)
        for row in schedule(rows):
            run(*row)
    print("Number of comparable reference results", len(seen))
    for path in sorted((ROOT / "models").glob("*/*")):
        print(sha(path), " ", path, file=checksums, sep="")
