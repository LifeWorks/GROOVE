"""Import observed 9ou rank records and change rank count and worker mode on restart."""
import csv
from hashlib import sha256
import os
from pathlib import Path
import socket
import subprocess
import sys
from zipfile import ZipFile

ROOT = Path(sys.argv[1])
DATA = Path("rust/reports/9ou")
LAYOUTS = {
    "serial": ("", 0, 1, ""),
    "rayon": ("-rayon", 0, 4, ""),
    "replica": ("-mpi", 2, 1, ""),
    "owner": ("-mpi", 1, 1, "--resident-motion"),
    "local": ("-mpi", 4, 1, "--local-motion"),
    "resident": ("-mpi", 4, 1, "--resident-motion"),
    "hybrid": ("-hybrid", 2, 2, "--resident-motion"),
    "block": ("-hybrid", 2, 2, "--resident-motion"),
}


def invoke(folder, engine, args, name, end):
    suffix, ranks, threads, worker = LAYOUTS[engine]
    settings = dict(NERDSS_MPI_BLOCKS=str(int(engine == "block")), RAYON_NUM_THREADS=str(threads))
    cmd = []
    if ranks:
        cmd = ["mpiexec", "--host", socket.gethostname()+":4", "--map-by", f"slot:PE={threads}",
               "--bind-to", "core", "--mca", "pml", "ob1", "--mca", "btl", "self," + os.environ.get("GROOVE_OMPI_SHM", "vader"), "-np", str(ranks)]
        for key in settings:
            cmd += ["-x", key]
    cmd += [ROOT/"cargo/debug"/("nerdss-rs"+suffix), "-f", "model.inp",
            *args, "--out", name, "--until", str(end), "--export-cpp"]
    if worker:
        cmd.append(worker)
    with (folder/(name+".log")).open("w") as log:
        rc = subprocess.run(cmd, env={**os.environ, **settings}, cwd=folder,
                            stdout=log, stderr=log, timeout=75).returncode
    if rc:
        print((folder/(name+".log")).read_text()[:1500])
        raise RuntimeError((folder, name, rc))
    dest = folder/name
    files = {p.relative_to(dest).as_posix(): sha256(p.read_bytes()).hexdigest()
             for p in sorted(dest.rglob("*")) if p.is_file()}
    return files


def signature(files):
    return sha256("".join(f"{v}  {k}\n" for k, v in sorted(files.items())).encode()).hexdigest()


def counts(dest):
    with (dest/"copy_numbers_time.dat").open() as stream:
        return list(csv.reader(stream))[1:]


def measure(mode, step, direct, writer):
    folder = ROOT/mode
    source = ["--import-cpp", f"frame_{step}.dat", "--cpp-rng", f"state_{step}.gsl"]
    cut = (step+11)//2
    records, samples = {}, {}
    plan = [(engine, engine, step, 11, source, "serial") for engine in LAYOUTS]
    plan.extend([
        ("prefix", "serial", step, cut, source, "prefix"),
        ("pause", "hybrid", step, cut, source, "prefix"),
        ("suffix", "serial", cut, 11, ["-r", f"{step}-prefix/restart.rsdat"], "suffix"),
        ("handoff", "resident", cut, 11, ["-r", f"{step}-pause/restart.rsdat"], "suffix"),
        ("export", "serial", cut, 11, ["--import-cpp", f"{step}-prefix/restart.dat",
                                      "--cpp-rng", f"{step}-prefix/rng_state"], "export"),
        ("return", "block", cut, 11, ["--import-cpp", f"{step}-pause/restart.dat",
                                     "--cpp-rng", f"{step}-pause/rng_state"], "export"),
    ])
    for tag, engine, start, end, args, reference in plan:
        name = f"{step}-{tag}"
        files = invoke(folder, engine, args, name, end)
        records[tag] = files
        data = counts(folder/name)
        samples[tag] = data
        assert len(data) == end-start+1 and all(sum(map(int, row[1:])) == 108 for row in data)
        assert all(row[0] == direct[mode, t]["time"] for t, row in enumerate(data, start))
        if start == step:
            assert data[0][1:] == [direct[mode, step][s] for s in "UP"]
        target = records[reference]
        assert files == target, (mode, step, tag, [k for k in files.keys() | target.keys()
                                                  if files.get(k) != target.get(k)])
        assert data == samples["serial"][start-step:end-step+1]
        if end == 11:
            assert files["rng_state"] == records["serial"]["rng_state"]
            if reference != "export":
                assert files["restart.rsdat"] == records["serial"]["restart.rsdat"]
        row = [mode, step, tag, engine, *LAYOUTS[engine][1:3], start, end, reference, len(data), len(files),
               signature(files), files["restart.rsdat"], files["rng_state"], files["final_coords.xyz"]]
        writer.writerow(row)
    print(mode, step, cut, len(records), signature(records["serial"]))


def main():
    with ZipFile(DATA/"rank_inputs.zip") as archive:
        archive.extractall(ROOT)
    with (DATA/"direct.tsv").open() as stream:
        direct = {(r["mode"], int(r["step"])): r for r in csv.DictReader(stream, delimiter="\t")}
    for (mode, t), row in direct.items():
        if t:
            for key, name in (("record", f"frame_{t}.dat"), ("generator", f"state_{t}.gsl")):
                assert sha256((ROOT/mode/name).read_bytes()).hexdigest() == row[key]
    with (ROOT/"rank_workers.tsv").open("w") as file:
        writer = csv.writer(file, delimiter="\t", lineterminator="\n")
        writer.writerow(("mode step part engine ranks threads start end reference rows files "
                         "tree native rng final").split())
        for mode in ("stock", "fast"):
            for t in range(1, 12):
                measure(mode, t, direct, writer)
                file.flush()


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main()
