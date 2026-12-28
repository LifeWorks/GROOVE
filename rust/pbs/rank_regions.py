"""Compare all particle rows, states and merged counts on an independent distributed stream."""
import csv
from hashlib import sha256
import os
from pathlib import Path
import socket
import subprocess
import sys
from zipfile import ZipFile

ROOT = Path(sys.argv[1])
BIN = ROOT/"cargo/debug"
DATA = Path("rust/reports/9ou")
IDS = set(range(108))


def table(path):
    with path.open() as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def digest(rows):
    return sha256("".join(row+"\n" for row in rows).encode()).hexdigest()


def merged(*args):
    return subprocess.check_output([BIN/"nerdss-data", *map(str, args)], timeout=40, text=True).splitlines()


def invoke(folder, name, args, end, ranks=0, threads=1, balance=False, expected_error=None):
    prefix = []
    if ranks:
        prefix = ["mpiexec", "--host", socket.gethostname()+":4", "--map-by", f"slot:PE={threads}",
                  "--bind-to", "core", "--mca", "pml", "ob1", "--mca", "btl", "self," + os.environ.get("GROOVE_OMPI_SHM", "vader"),
                  "-np", str(ranks), "-x", "RAYON_NUM_THREADS"]
    suffix = "" if not ranks else "-mpi" if threads == 1 else "-hybrid"
    cmd = [*prefix, BIN/("nerdss-rs"+suffix), "-f", "model.inp", *args, "--until", str(end), "--out", name]
    if ranks:
        grid = {1: "1x1x1", 2: "1x2x1", 4: "2x1x2"}[ranks]
        cmd.extend(["--distributed", grid, "--rank-output", "--profile-exchange"])
    if balance:
        cmd.extend(["--rebalance-hierarchical", "2"])
    log = folder/(name+".log")
    with log.open("w") as stream:
        rc = subprocess.run(cmd, cwd=folder, env=dict(os.environ, RAYON_NUM_THREADS=str(threads)),
                            stdout=stream, stderr=stream, timeout=90).returncode
    if expected_error is not None:
        if not rc or expected_error not in log.read_text():
            raise RuntimeError((name,rc,log.read_text()[:1200]))
        return
    if rc:
        print(log.read_text()[:1300])
        raise RuntimeError((name, rc))
    return folder/name


def original(folder, k, ref):
    target = invoke(folder, f"at-{k}", ["--import-cpp", f"frame_{k}.dat", "--cpp-rng", f"state_{k}.gsl"], k)
    path = target/"restart.rsdat"
    lines = path.read_text().splitlines()
    assert lines[0].split()[:2] == ["NERDSS-RS", "2"] and int(lines[1].split()[1]) == k
    points = {}
    for line in lines[3:111]:
        who, kind, x, y, z, dx, dy, dz, state = line.split()
        assert kind == dx == dy == dz == "0"
        points[int(who)] = (x, y, z, int(state))
    assert points.keys() == IDS and sum(row[3] for row in points.values()) == int(ref["P"])
    return path, points


def observe(dest, n, first, end):
    times = list(range(first, end+1))
    owners = {t: {} for t in times}
    for rank in range(n):
        rows = table(dest/f"events-{rank}.tsv")
        assert [int(row["step"]) for row in rows] == times
        assert all(row[k] == "0" for row in rows for k in ("dimers", "associations", "releases"))
        exchange = table(dest/f"exchange-{rank}.tsv")
        assert len(exchange) == end-first
        for row in table(dest/f"particles-{rank}.tsv"):
            t, who = int(row["step"]), int(row["id"])
            assert who not in owners[t]
            owners[t][who] = rank
    assert all(group.keys() == IDS for group in owners.values())
    migrations = sum(owners[t][i] != owners[t+1][i] for t in times[:-1] for i in IDS)
    poses = merged("domains", "--ranks", n, dest)
    counts = merged("counts", *(dest/f"DATA/copy_numbers_time_{r}.dat" for r in range(n)))
    hist = merged("histogram", *(dest/f"DATA/histogram_complexes_time_{r}.dat" for r in range(n)))
    assert len(poses) == 1+108*len(times) and len(counts) == len(times)+1
    frames = {t: {} for t in times}
    for row in csv.DictReader(poses, delimiter="\t"):
        t, who = int(row["step"]), int(row["id"])
        assert row["kind"] == "0" and row["partner"] == "-" and who not in frames[t]
        frames[t][who] = (row["x"], row["y"], row["z"], int(row["state"]))
    assert all(group.keys() == IDS for group in frames.values())
    for t, (clock, u, p) in zip(times, list(csv.reader(counts))[1:]):
        assert abs(float(clock)-t*1e-7) < 1e-15
        assert int(u)+int(p) == 108 and int(p) == sum(pt[3] for pt in frames[t].values())
    assert (dest/f"restart-{end}/manifest").is_file()
    return frames, migrations, [digest(lines) for lines in (poses, counts, hist)]


def measure(mode, k, row, writer, witness):
    folder = ROOT/mode
    native, initial = original(folder, k, row)
    cut = (k+11)//2
    stock = ["--import-cpp", f"frame_{k}.dat"]
    state = ["--import-native", native]
    resume = ["-r", f"{k}-pause/restart-{cut}/manifest"]
    reference = {}
    by_part = {}
    for name, n, threads, start, end, args, seed, balance in (
            ("one", 1, 1, k, 11, stock, 19, False),
            ("hybrid", 2, 2, k, 11, stock, 19, False),
            ("native", 4, 1, k, 11, state, 19, True),
            ("pause", 4, 1, k, cut, stock, 19, True),
            ("same", 4, 1, cut, 11, resume, None, True),
            ("fewer", 2, 2, cut, 11, resume, None, False),
            ("single", 1, 1, cut, 11, resume, None, False),
            ("alternate", 2, 1, k, 11, state, 53, False)):
        source = [*args, "-s", str(seed)] if seed is not None else args
        dest = invoke(folder, f"{k}-{name}", source, end, n, threads, balance)
        frames, migrated, files = observe(dest, n, start, end)
        if name == "one":
            assert frames[k] == initial
            reference = frames
            for t, frame in frames.items():
                p = sum(v[3] for v in frame.values())
                changed = 0 if t == k else sum(pt[3] != frames[t-1][i][3] for i, pt in frame.items())
                fingerprint = digest(["\t".join([str(i), *map(str, frame[i])]) for i in sorted(frame)])
                witness.writerow([mode, k, t, 108-p, p, changed, fingerprint])
        if name == "alternate":
            assert frames[k] == initial
            assert k == 11 or frames[k+1] != reference[k+1]
        else:
            assert all(frame == reference[t] for t, frame in frames.items()), (mode, k, name)
        check = {"native": "one", "hybrid": "one", "single": "same", "fewer": "same"}.get(name, name)
        by_part[name] = files
        assert files == by_part[check], (mode, k, name, files, by_part[check])
        writer.writerow([mode, k, name, n, threads, seed if seed else "-", start, end, int(balance),
                         len(frames), migrated, check, *files])
    print(mode, k, cut, len(reference), by_part["one"][0])


def main():
    with ZipFile(DATA/"rank_inputs.zip") as archive:
        archive.extractall(ROOT)
    direct = {(r["mode"], int(r["step"])): r for r in table(DATA/"direct.tsv")}
    with (ROOT/"regions.tsv").open("w") as f, (ROOT/"frames.tsv").open("w") as g:
        writer = csv.writer(f, delimiter="\t", lineterminator="\n")
        witness = csv.writer(g, delimiter="\t", lineterminator="\n")
        writer.writerow("mode origin part ranks threads seed start end rebalance frames migrated reference poses counts hist".split())
        witness.writerow("mode origin step U P changed particles_sha256".split())
        for mode in ("stock", "fast"):
            for k in range(1, 12):
                row = direct[mode, k]
                for key, name in (("record", f"frame_{k}.dat"), ("generator", f"state_{k}.gsl")):
                    assert sha256((ROOT/mode/name).read_bytes()).hexdigest() == row[key]
                measure(mode, k, row, writer, witness)
                f.flush()
                g.flush()


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main()
