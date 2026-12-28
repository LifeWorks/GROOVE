"""Finite Open MPI upgrade validation and timing plan. Run via mpi_matrix.pbs."""
import hashlib
import statistics
import subprocess

import rsmpi_compare as suite


def downstream():
    reader = suite.serial.with_name("nerdss-data")
    table = suite.table("readers", "engine source command bytes digest")
    expected = {}
    for index, engine in enumerate(["serial", *suite.engines]):
        author = "serial" if not index else suite.predecessor(index-1)
        first = suite.root / "free" / author if index else suite.root / "serial/free"
        last = suite.root / "free_resume" / engine if index else suite.root / "serial/free_resume"
        for kind, name in [("counts", "copy_numbers_time.dat"),
                           ("histogram", "histogram_complexes_time.dat"), ("xyz", "trajectory.xyz")]:
            for command, files in [([kind], [last / name]), (["join", kind], [first / name, last / name])]:
                data = subprocess.check_output([reader, *command, *files], timeout=30)
                key = "-".join(command)
                assert data and data == expected.setdefault(key, data), (engine, key)
                table.writerow([engine, author, key, len(data), hashlib.sha256(data).hexdigest()])


def verify():
    # New launch paths on one host and both allocated hosts. The timing
    # experiment also verifies every larger case against its serial warmup.
    args = ["-f", suite.pair, "-s", "123", "--until", "4"]
    suite.serial_control("contact", args)
    for nodes in (1, 2):
        for ranks, threads in [(n, 1) for n in (1, 2, 4, 8) if n >= nodes] + [(4, 2)]:
            for engine in ("ompi4", "ompi5"):
                dest = suite.root / "contact" / f"{engine}-{nodes}-{ranks}-{threads}"
                suite.run("contact", engine, ranks, threads, 0, ["--local-contacts", *args], dest, nodes)
    suite.domains()
    suite.native()
    downstream()


def configurations():
    yield "serial", 1, 1, 1
    for threads in (1, 2, 4, 8):
        yield "rayon", 1, 1, threads
    for nodes in (1, 2):
        for ranks, threads in [(n, 1) for n in (1, 2, 4, 8) if n >= nodes] + [(4, 2)]:
            for engine in ("ompi4", "ompi5"):
                yield engine, nodes, ranks, threads
            if ranks in (4, 8) and threads == 1:
                yield "mpich", nodes, ranks, threads


def benchmark():
    configs = list(configurations())
    assert len(set(configs)) == len(configs) == 27
    summary = suite.table("summary", "case engine nodes ranks threads min_ns median_ns max_ns median_collectives_ns")
    for case, path, steps, mode in [("binding", suite.pair, 64, "--local-contacts"),
                                    ("resident", suite.root / "large.inp", 48, "--resident-motion")]:
        results = {key: [] for key in configs}
        for rep in range(4):
            # The serial warmup establishes the byte-for-byte oracle.
            offset = 7 * rep
            order = configs[offset:] + configs[:offset]
            if rep % 2:
                order.reverse()
            for key in order:
                engine, nodes, ranks, threads = key
                dest = suite.root / case / f"{engine}-{nodes}-{ranks}-{threads}-{rep}"
                args = ["-f", path, "-s", "123", "--until", str(steps)]
                if engine not in ("serial", "rayon"):
                    args.insert(0, mode)
                result = suite.run(case, engine, ranks, threads, rep, args, dest, nodes)
                if rep:
                    results[key].append(result)
        for key, records in results.items():
            assert len(records) == 3
            elapsed, collective = zip(*records)
            summary.writerow([case, *key, *sorted(elapsed), statistics.median(collective)])


if __name__ == "__main__":
    assert __debug__ and suite.matrix in ("verify", "benchmark", "parity", "errors")
    try:
        if suite.matrix == "benchmark":
            benchmark()
        elif suite.matrix == "errors":
            import backend_cases
            backend_cases.failures()
        else:
            verify()
            if suite.matrix == "parity":
                import backend_cases
                backend_cases.verify()
        hosts = list(suite.root.glob("cpu-*.txt"))
        assert len(hosts) == 2 and len({path.read_text() for path in hosts}) == 1, hosts
        print("Matched CPUs", *(p.name for p in hosts), hosts[0].read_text().strip())
    finally:
        for stream in suite.streams:
            stream.close()
