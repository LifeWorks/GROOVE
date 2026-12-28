"""Fixed MPI transport comparison using the existing solver and fixtures."""
from collections import defaultdict
import csv
import hashlib
import os
from pathlib import Path
import statistics
import subprocess
import time

import domain_rules

root = Path.cwd()
src = root / "source"
tools = src / "rust/pbs"
suite = src / "sample_inputs/VALIDATE_SUITE"
fixtures = src / "rust/tests/fixtures/pair"
pair = suite / "bimolecular_reversible/rev_3D/parms3d.inp"
free = suite / "unimolecular_reverse/uni_reverse.inp"
nodes = int(os.environ["NODES"])
hosts = [line.split()[1] for line in Path("allocation").read_text().splitlines()]
matrix = os.environ.get("GROOVE_MPI_MATRIX")
cores = 8 if matrix else 64 // nodes
assert len(hosts) == nodes
builds = {kind: Path(os.environ["PBS_ROOT"]) / os.environ[kind.upper()+"_BUILD"] / "cargo/release"
          for kind in (("ompi4", "ompi5", "mpich") if matrix else ("ompi", "mpich"))}
serial = builds["ompi4" if matrix else "ompi"] / "nerdss-rs"
engines = (["ompi4", "ompi5", "rsmpi4", "rsmpi5", "mpich"] if matrix
           else ["baseline", "rsmpi", "mpich"])


def predecessor(index):
    if matrix == "parity":
        # Include both direct/portable directions in the same MPI matrix.
        return ["ompi5", "rsmpi5", "ompi4", "mpich", "rsmpi4"][index]
    if matrix:
        return ["ompi5", "ompi4", "mpich", "rsmpi4", "rsmpi5"][index]
    return engines[index-1]
captured = {}
streams = []
placements = {}
reference_calls = {}
timing_columns = {"traffic": {"communication_ns", "step_ns", "partition_ns"},
                  "exchange": {"pack_ns", "post_ns", "wait_ns", "unpack_ns"}}


def table(name, columns):
    stream = Path(name + ".tsv").open("w", buffering=1)
    streams.append(stream)
    out = csv.writer(stream, delimiter="\t", lineterminator="\n")
    out.writerow(columns.split())
    return out


if matrix:
    clocks = table("clocks", "case engine nodes ranks threads rep rank physical cpus ready_epoch_ns init_ns solve_ns")
    timings = table("timings", "case engine nodes ranks threads rep start_epoch_ns startup_ns max_init_ns max_solve_ns")
runs = table("runs", "case engine nodes ranks threads rep elapsed_ns slowest_rank_collectives_ns files digest")
collectives = table("calls", "case engine nodes ranks threads rep rank operation calls ns")
placement = table("placement", ("nodes " if matrix else "") + "ranks threads rank host cpus")
audit = table("host_check", "case engine ranks threads rep rank physical inherited")
events = table("events", "case engine ranks proposals cross releases migrations frames_sha256 events_sha256 histories_sha256")
exchange = table("exchange", "case engine rank steps alltoall_calls allgather_calls idle_routes pack_ns post_ns wait_ns unpack_ns")
files = table("files", "case file sha256")


def environment(backend):
    exports = ("LD_LIBRARY_PATH PATH FI_PROVIDER MPICC OPAL_PREFIX GROOVE_OMPI_SHM PRTE_MCA_prte_tmpdir_base OMP_NUM_THREADS OPENBLAS_NUM_THREADS").split()
    env = dict(os.environ, BACKEND=backend)
    for name in exports:
        if name not in ("PATH", "LD_LIBRARY_PATH"):
            env.pop(name, None)
    output = subprocess.check_output(["bash", "-c",
        'set -e; source "$0"; for k in "$@"; do printf "%s=%s\\n" "$k" "${!k-}"; done',
        tools / "rsmpi_env.sh", *exports], text=True, env=env)
    env.update(dict(line.split("=", 1) for line in output.splitlines() if not line.endswith("=")))
    if matrix:
        env["NERDSS_MPI_STARTUP"] = "1"
        if backend.startswith("ompi"):
            assert env["GROOVE_OMPI_SHM"] == {"ompi4": "vader", "ompi5": "sm"}[backend]
        print(backend, env["MPICC"], env.get("GROOVE_OMPI_SHM", env.get("FI_PROVIDER")))
    return env


def allocated_cpus():
    """Record PBS affinity before invoking launchers with different inheritance (#640)."""
    probe = root / "pbs-cpus"
    probe.mkdir()
    # Use one unbound process per host under Open MPI's native TM launch.
    # The separate Hydra launcher must be able to use these same CPUs.
    env = envs["ompi4" if matrix else "ompi"]
    launch = ["mpiexec", "--bind-to", "none", "--map-by", "ppr:1:node", "-n", str(nodes),
              "--mca", "pml", "ob1", "--mca", "btl", "self," + env["GROOVE_OMPI_SHM"]
              + (",tcp" if nodes == 2 else ""), "python3", "-B", tools / "rsmpi_cpus.py", probe]
    subprocess.run(["timeout", "-k", "10s", "60s", *launch], env=env,
                   stdin=subprocess.DEVNULL, check=True)
    rows = table("cpu_plan", "host cpus")
    plan = {}
    for name in hosts:
        host = name.split(".")[0]
        records = list(probe.glob(host + "-*"))
        assert len(records) == 1, (host, records)
        cpus = records[0].read_text().split()[:cores]
        assert len(set(cpus)) == cores, (name, cpus)
        (probe / (host + ".slots")).write_text(" ".join(cpus) + "\n")
        rows.writerow([host, ",".join(cpus)])
        print("PBS cores", host, *cpus)
        plan[host] = cpus
    return plan


envs = {b: environment(b) for b in builds}
cpu_plan = allocated_cpus()


def digest(folder, case):
    result = {}
    for path in sorted(folder.rglob("*")):
        if not path.is_file():
            continue
        name = str(path.relative_to(folder))
        kind = path.name.split("-")[0]
        payload = path.read_bytes()
        if kind in timing_columns and path.suffix == ".tsv":
            rows = payload.splitlines()
            cols = rows[0].decode().split("\t")
            skip = timing_columns[kind]
            assert skip <= set(cols)
            payload = b"\n".join(b"\t".join(v for k, v in zip(cols, row.split(b"\t"))
                                            if k not in skip) for row in rows)
        result[name] = hashlib.sha256(payload).hexdigest()
    assert result
    if case not in captured:
        captured[case] = result
        for name, checksum in result.items():
            files.writerow([case, name, checksum])
    expected = captured[case]
    assert result == expected, (case, folder, [k for k in result.keys() | expected.keys()
                                               if result.get(k) != expected.get(k)][:10])
    return len(result), hashlib.sha256(repr(result).encode()).hexdigest()


def run(case, engine, ranks, threads, rep, options, dest, nodes=nodes):
    local = engine in ("serial", "rayon")
    backend = ("ompi4" if local else engine.replace("rsmpi", "ompi")) if matrix else (
        "mpich" if engine == "mpich" else "ompi")
    env = dict(os.environ, GROOVE_LOCAL_RANK="0") if local else envs[backend]
    active = hosts[:nodes]
    ppn = ranks // nodes
    assert ppn * nodes == ranks and 0 < ppn * threads <= cores
    if local:
        assert nodes == ranks == 1
        exe = "nerdss-rs" if engine == "serial" else "nerdss-rs-rayon"
    elif engine in ("baseline", "ompi4", "ompi5"):
        exe = "nerdss-rs-hybrid" if threads > 1 else "nerdss-rs-mpi"
    else:
        exe = "nerdss-rs-rsmpi-hybrid" if threads > 1 else "nerdss-rs-rsmpi"
    ident = [case, engine, nodes, ranks, threads, rep]
    log = root / "logs" / ("-".join(map(str, ident)) if matrix else f"{case}-{engine}-{ranks}-{threads}-{rep}")
    log.mkdir(parents=True)
    if local:
        launch = []
    elif backend.startswith("ompi"):
        affinity = [] if matrix and nodes == 2 else ["--host", ",".join(f"{h}:{cores}" for h in active)]
        launch = ["mpiexec", *affinity, "-np", str(ranks),
                  "--map-by", f"ppr:{ppn}:node", "--bind-to", "none",
                  "--mca", "pml", "ob1", "--mca", "btl", f"self,{env['GROOVE_OMPI_SHM']}" + (",tcp" if nodes == 2 else "")]
    else:
        launcher = ["-launcher", "fork"] if nodes == 1 else ["-launcher", "ssh", "-hosts", ",".join(active)]
        launch = ["mpiexec", *launcher, "-bind-to", "none", "-ppn", str(ppn), "-n", str(ranks)]
    dest.parent.mkdir(parents=True, exist_ok=True)
    cmd = ["timeout", "-k", "15s", "150s", *launch, "bash", tools / "rsmpi_rank.sh", str(threads),
           str(ppn), log, builds[backend] / exe, *options, "--out", dest]
    if matrix:
        (log / "argv.txt").write_text("\n".join(map(str, cmd)) + "\n")
    with (log / "launch.log").open("w") as out:
        epoch = time.time_ns()
        start = time.monotonic_ns()
        proc = subprocess.run(cmd, stdout=out, stderr=out, env=env, stdin=subprocess.DEVNULL)
        elapsed = time.monotonic_ns()-start
    if proc.returncode:
        for path in [log/"launch.log", *sorted(log.glob("*.err"))[:3]]:
            print(path, path.read_text(errors="replace")[-1100:])
        proc.check_returncode()
    total_ns = []
    samples = []
    counts = []
    mapping = []
    by_host = defaultdict(set)
    for rank in range(ranks):
        number, host, mask, inherited = (log / f"{rank}.place").read_text().split()
        host = host.split(".")[0]
        audit.writerow([case, engine, ranks, threads, rep, rank, host, inherited])
        cpus = set(mask.split(","))
        assert int(number) == rank and len(cpus) == threads and not (cpus & by_host[host])
        begin = (rank % ppn) * threads
        assert mask.split(",") == cpu_plan[host][begin:begin + threads], (rank, host, mask)
        by_host[host].update(cpus)
        mapping.append((rank, host, mask))
        totals = {}
        lines = (log / f"{rank}.err").read_text().splitlines()
        if matrix:
            assert host == active[rank // ppn].split(".")[0], (rank, host, active)
            if local:
                ready = init = solve = 0
            else:
                [init_line] = [s for s in lines if s.startswith("mpi_startup ")]
                [solve_line] = [s for s in lines if s.startswith("mpi_solve ")]
                source, ready, init = map(int, init_line.split()[1:])
                solved, solve = map(int, solve_line.split()[1:])
                assert source == solved == rank and min(ready, init, solve) > 0
            samples.append((ready, init, solve))
            clocks.writerow([*ident, rank, host, mask, ready, init, solve])
        for line in lines:
            if not line.startswith("collective_profile "):
                continue
            _, source, kind, calls, ns = line.split()
            assert int(source) == rank and kind not in totals
            collectives.writerow([case, engine, nodes, ranks, threads, rep, rank, kind, calls, ns])
            totals[kind] = int(ns)
            counts.append((rank, kind, int(calls)))
        assert set(totals) == (set() if local else {"alltoall", "allgather", "scatter", "gather", "broadcast"})
        total_ns.append(sum(totals.values()))
    if matrix:
        startup = 0 if local else samples[0][0] - epoch
        assert local or 0 < startup < elapsed, (ident, startup, elapsed)
        timings.writerow([*ident, epoch, startup, max(s[1] for s in samples), max(s[2] for s in samples)])
    assert set(by_host) == {h.split(".")[0] for h in active}
    assert len(by_host) == nodes and all(len(v) == ppn * threads for v in by_host.values())
    key = (nodes, ranks, threads) if matrix else (ranks, threads)
    if key not in placements:
        for item in mapping:
            placement.writerow([*key, *item])
    assert placements.setdefault(key, mapping) == mapping, (key, engine, "placement mismatch")
    if not local:
        assert reference_calls.setdefault((case, key), counts) == counts, (case, key, "collective counts")
    entries, signature = digest(dest, case)
    runs.writerow([case, engine, nodes, ranks, threads, rep, elapsed, max(total_ns), entries, signature])
    print(*ident, elapsed, max(total_ns), entries)
    return elapsed, max(total_ns)


def serial_control(case, args):
    dest = root / "serial" / case
    dest.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run([serial, *args, "--out", dest], check=True, timeout=90)
    digest(dest, case)
    return dest


def domains():
    baseline = None
    archive = next(row for row in domain_rules.table(src / "rust/reports/9dj/rules.tsv")
                   if row["model"] == "three" and row["seed"] == "1" and row["layout"] == "four")
    for case, grid, ranks, threads, first in [("four", "2x2x1", 4, 1, 0), ("resume", "2x1x1", 2, 2, 8)]:
        for index, engine in enumerate(engines):
            parent = root / "domains" / engine
            dest = parent / "three/1" / case
            args = ["--distributed", grid, "--profile-exchange", "-f", fixtures / "distributed_many.inp",
                    "--until", "32"]
            if first:
                # Every backend consumes a checkpoint produced by another one.
                source = root / "domains" / predecessor(index) / "three/1/four/restart-8/manifest"
                args += ["-r", source]
            else:
                args += ["-s", "1", "-c", fixtures / "distributed_many.txt"]
            run(case, engine, ranks, threads, 0, args, dest)
            layout = (case, grid, ranks, threads, "-", first, 32, 0)
            check = domain_rules.inspect(parent, "three", 1, layout)
            stats = check[3]
            hashes = [domain_rules.digest(items) for items in check[:3]]
            events.writerow([case, engine, ranks, *(stats[k] for k in ("proposals", "cross", "releases", "migrations")), *hashes])
            if baseline is None:
                baseline = check
                assert hashes == [archive[n+"_sha256"] for n in ("frames", "events", "histories")]
                assert stats["proposals"] == 31 and stats["cross"] == 20 and stats["migrations"] == 5
            for actual, full in zip(check[:3], baseline[:3]):
                for step, values in actual.items():
                    assert full[step] == values, (case, engine, step)
            for rank in range(ranks):
                profile = domain_rules.table(dest / f"exchange-{rank}.tsv")
                assert len(profile) == 32 - first
                keys = "alltoall_calls allgather_calls idle_routes pack_ns post_ns wait_ns unpack_ns".split()
                exchange.writerow([case, engine, rank, len(profile),
                                   *(sum(int(row[k]) for row in profile) for k in keys)])


def native():
    args = ["-f", free, "-s", "123", "--until", "19"]
    first = serial_control("free", args)
    second = serial_control("free_resume", ["-f", free, "-r", first/"restart.rsdat", "--until", "39"])
    full = root / "serial/full"
    subprocess.run([serial, "-f", free, "-s", "123", "--until", "39", "--out", full], check=True, timeout=90)
    assert (full/"restart.rsdat").read_bytes() == (second/"restart.rsdat").read_bytes()
    for engine in engines:
        run("free", engine, 4, 1, 0, ["--resident-motion", *args], root / "free" / engine)
    for index, engine in enumerate(engines):
        old = root / "free" / predecessor(index) / "restart.rsdat"
        run("free_resume", engine, 2, 2, 0, ["--resident-motion", "-f", free, "-r", old, "--until", "39"],
            root / "free_resume" / engine)


def scaling():
    args = ["-f", pair, "-s", "123", "--until", "64"]
    serial_control("binding", args)
    summary = table("summary", "engine nodes ranks threads runs median_wall_s median_slowest_collectives_s")
    repeats = {}
    layouts = [(n, 1) for n in [1, 2, 4, 8, 16, 32, 64] if n >= nodes] + [(4, 2)]
    for ranks, threads in layouts:
        for rep in range(3):
            for engine in engines[rep:] + engines[:rep]:
                dest = root / "binding" / f"{engine}-{ranks}-{threads}-{rep}"
                result = run("binding", engine, ranks, threads, rep, ["--local-contacts", *args], dest)
                repeats.setdefault((engine, ranks, threads), []).append(result)
        for engine in engines:
            times = repeats[engine, ranks, threads]
            summary.writerow([engine, nodes, ranks, threads, len(times),
                              *(statistics.median(t) / 1e9 for t in zip(*times))])


if __name__ == "__main__":
    assert __debug__
    try:
        domains()
        native()
        scaling()
    finally:
        for stream in streams:
            stream.close()
