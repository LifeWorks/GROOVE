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
    # Rank one alone rejects the CLI. Other ranks enter the normal solver.
    # A timeout or launcher-only error cannot count as propagation.
    records = suite.table("aborts", "engine rank exit elapsed_ns origin")
    for engine in suite.engines:
        backend = engine.replace("rsmpi", "ompi")
        env = suite.envs[backend]
        cmd = ["mpiexec"]
        if backend == "mpich":
            cmd += ["-launcher", "ssh", "-hosts", ",".join(suite.hosts), "-ppn", "1"]
        else:
            cmd += ["--map-by", "ppr:1:node", "--bind-to", "none", "--mca", "pml", "ob1",
                    "--mca", "btl", "self,"+env["GROOVE_OMPI_SHM"]+",tcp"]
        exe = "nerdss-rs-mpi" if engine.startswith("ompi") else "nerdss-rs-rsmpi"
        folder = suite.root / "rejected" / engine
        folder.mkdir(parents=True)
        dispatch = r'''
rank=${OMPI_COMM_WORLD_RANK:-${PMI_RANK:?}}
folder=$1
shift
if [ "$rank" = 1 ]; then set -- "$@" --backend-invalid-option; fi
exec "$@" 2>"$folder/$rank.stderr"
'''
        cmd += ["-n", "2", "bash", "-c", dispatch, "rank", folder, suite.builds[backend]/exe,
                "-f", suite.free, "-s", "123", "--until", "4", "--out", folder/"output"]
        start = time.monotonic_ns()
        with (folder/"launcher.log").open("w") as log:
            status = subprocess.run(["timeout", "-k", "10s", "60s", *cmd], env=env,
                                    stdin=subprocess.DEVNULL, stdout=log, stderr=log).returncode
        elapsed = time.monotonic_ns()-start
        message = "rank 1: unknown or repeated argument --backend-invalid-option"
        origin = (folder/"1.stderr").read_text(errors="replace")
        records.writerow([engine, 1, status, elapsed, message if message in origin else "missing"])
        assert status not in (0, 124, 125, 126, 127, 137) and elapsed < 60_000_000_000
        assert message in origin, (engine, status, origin)
        assert not (folder/"output/restart.rsdat").exists()
    print("PASS single-rank CLI errors terminate all five jobs before timeout")


def verify():
    table = suite.table("restart_edges", "writer reader from_ranks to_ranks workers")
    for i, reader in enumerate(suite.engines):
        table.writerow([suite.predecessor(i), reader, 4, 2, 2])
    dynamic()
    failures()
