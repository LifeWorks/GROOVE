"""Remaining adapter checks in the integrated PBS allocation."""
import hashlib
import subprocess
import time

import domain_population as population
import rsmpi_compare as suite


def dynamic():
    # One existing P11 population case and its independent ID, geometry,
    # trajectory, counter, creation and destruction oracle. Use its own seed.
    where = suite.root / "population"
    where.mkdir()
    population.prepare(where, suite.src / "rust/tests/fixtures/point_types")
    seed = population.seeds[0]
    label, grid, ranks, _, source, start, end, period = next(
        row for row in population.layouts if row[0] == "balanced")
    layout = label, grid, ranks, 2, source, start, end, period
    assert start == 0 and end == 24 and ranks == 4 and period == 3
    case = "mix"
    expected = population.reference(case, seed)
    reader = suite.serial.with_name("nerdss-data")
    summary = suite.table("population", "engine case seed layout ranks start end "
                          + " ".join(population.keys) + " max_error frames counts observables centers histogram cif")
    args = ["--distributed", grid, "--rebalance-hierarchical", str(period),
            "--profile-exchange", "--rank-output", "-f", where/"input/mix.inp",
            "-c", where/"input/mix.txt", "-s", str(seed), "--until", str(end)]
    baseline = None
    for engine in suite.engines:
        folder = where / engine / str(seed) / label
        suite.run("population", engine, ranks, 2, 0, args, folder)
        row = population.inspect(folder, reader, case, layout, expected)
        logs = []
        for command in [["histogram", *(folder/f"DATA/histogram_complexes_time_{r}.dat" for r in range(ranks))],
                        ["merge-cif", "--ranks", str(ranks), "--step", str(end), folder/"PDB"]]:
            data = subprocess.check_output([reader, *command], timeout=45)
            assert data, command
            (folder/(command[0]+".merged")).write_bytes(data)
            logs.append(hashlib.sha256(data).hexdigest())
        if baseline is None:
            baseline = row, logs
        assert baseline == (row, logs)
        summary.writerow([engine, *row, *logs])
    print("PASS mixed population, hierarchical partitioning and rank readers")


def failures():
    # #645. Agreement precedes parsing. A bad local pool setting is a
    # separate failure in which the other rank has no input error.
    records = suite.table("aborts", "engine fault exit elapsed_ns reporting_ranks expected")
    tests = {"disagree": "ranks disagree on command arguments",
             "parse": "unknown or repeated argument --backend-invalid-option",
             "workers": "unsupported Rayon thread count"}
    for engine in suite.engines:
        backend = engine.replace("rsmpi", "ompi")
        env = suite.envs[backend]
        launch = ["mpiexec"]
        if backend == "mpich":
            launch += ["-launcher", "ssh", "-hosts", ",".join(suite.hosts), "-ppn", "1"]
        else:
            launch += ["--map-by", "ppr:1:node", "--bind-to", "none", "--mca", "pml", "ob1",
                       "--mca", "btl", "self,"+env["GROOVE_OMPI_SHM"]+",tcp"]
        for fault, message in tests.items():
            if engine.startswith("ompi"):
                exe = "nerdss-rs-hybrid" if fault == "workers" else "nerdss-rs-mpi"
            else:
                exe = "nerdss-rs-rsmpi-hybrid" if fault == "workers" else "nerdss-rs-rsmpi"
            folder = suite.root / "rejected" / engine / fault
            folder.mkdir(parents=True)
            dispatch = r'''
set -eu
rank=${OMPI_COMM_WORLD_RANK:-${PMI_RANK:?}}
folder=$1
fault=$2
shift 2
read -r physical </proc/sys/kernel/hostname
if [ ! -f "$PWD/cpu-$physical.txt" ]; then
    grep -m1 '^model name' /proc/cpuinfo >"$PWD/cpu-$physical.txt"
fi
export RAYON_NUM_THREADS=1
case "$fault:$rank" in
    disagree:1|parse:*) set -- "$@" --backend-invalid-option ;;
    workers:1) export RAYON_NUM_THREADS=0 ;;
esac
exec "$@" 2>"$folder/$rank.stderr"
'''
            cmd = [*launch, "-n", "2", "bash", "-c", dispatch, "rank", folder, fault,
                   suite.builds[backend]/exe, "-f", suite.free, "-s", "123",
                   "--until", "4", "--out", folder/"output"]
            start = time.monotonic_ns()
            with (folder/"launcher.log").open("w") as log:
                status = subprocess.run(["timeout", "-k", "10s", "60s", *cmd], env=env,
                                        stdin=subprocess.DEVNULL, stdout=log, stderr=log).returncode
            elapsed = time.monotonic_ns()-start
            sources = [str(r) for r in (0, 1) if f"rank {r}: {message}" in
                       (folder/f"{r}.stderr").read_text(errors="replace")]
            records.writerow([engine, fault, status, elapsed, ",".join(sources) or "-", message])
            assert status not in (0, 124, 125, 126, 127, 137) and elapsed < 60_000_000_000
            assert sources and (fault != "workers" or sources == ["1"]), (engine, fault, status, sources)
            assert not (folder/"output/restart.rsdat").exists()
            print("PASS rejected", engine, fault, status, elapsed)
    print("PASS all five stacks reject inconsistent, invalid and rank-local inputs")


def verify():
    table = suite.table("restart_edges", "writer reader from_ranks to_ranks workers")
    for i, reader in enumerate(suite.engines):
        table.writerow([suite.predecessor(i), reader, 4, 2, 2])
    dynamic()
    failures()
