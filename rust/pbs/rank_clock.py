"""Compare the MPI caller's iteration with the parser and a one-line control."""
import csv
import os
from hashlib import sha256
from pathlib import Path
import re
import shlex
import shutil
import socket
import subprocess
import sys

root = Path(sys.argv[1])
samples = Path("sample_inputs/VALIDATE_SUITE/unimolecular_reverse")
original = Path("bin/nerdss_mpi").resolve()
rng = "state_{}.gsl"
saved = "frame_{}.dat"
launch = ["mpiexec", "--host", socket.gethostname()+":4", "--bind-to", "none",
          "--mca", "pml", "ob1", "--mca", "btl", "self," + os.environ.get("GROOVE_OMPI_SHM", "vader"), "-np", "1"]


def build():
    command, = [shlex.split(line) for line in (root/"build.log").read_text().splitlines()
                if line.startswith("mpicxx ") and " EXEs/nerdss_mpi.cpp " in line]
    objects = [s for s in command if s.startswith("obj/") and s.endswith(".o")]
    assert len(objects) > 100
    source = Path("EXEs/nerdss_mpi.cpp").read_text()
    site = "                 observablesList, assemblyfile);"
    assert source.count(site) == 1
    observer = source.replace(site, site+r"""
    {
      std::ofstream record{"frame_" + std::to_string(simItr) + ".dat"};
      write_restart(simItr, record, params, simulVolume, moleculeList,
                    complexList, molTemplateList, forwardRxns, backRxns,
                    createDestructRxns, transmissionRxns, observablesList,
                    membraneObject, counterArrays);
      std::ofstream stream{"state_" + std::to_string(simItr) + ".gsl", std::ios::binary};
      stream.write(static_cast<const char*>(gsl_rng_state(r)), gsl_rng_size(r));
    }""")
    caller = "        trajFileName, transitionFileName, seed, counterArrays);"
    assert observer.count(caller) == 1
    adjusted = observer.replace(caller, caller+"\n    simItr = params.itrRestartFrom;")
    for tag, text in (("trace", observer), ("adjusted", adjusted)):
        path = root/(tag+".cpp")
        path.write_text(text)
        subprocess.run(["mpicxx", "-O0", "-std=c++0x", "-I/usr/include", "-Iinclude", "-o",
                        root/tag, path, *objects, "-lgsl", "-lgslcblas", "-lm"], check=True)
        print(tag, sha256(path.read_bytes()).hexdigest())


def prepare(tag, model):
    folder = root/tag
    folder.mkdir()
    shutil.copyfile(samples/"A.mol", folder/"A.mol")
    (folder/"model.inp").write_text(model)
    return folder


def invoke(folder, args):
    with (folder/"run.log").open("w") as file:
        return subprocess.run(args, cwd=folder, stdout=file, stderr=file, timeout=60).returncode


def read(folder, engine):
    key = "rust/copy_numbers_time.dat" if engine == "rust" else "DATA/copy_numbers_time_0.dat"
    if not (folder/key).is_file():
        return []
    with (folder/key).open() as f:
        return list(csv.reader(f))[1:]


def iteration(path):
    if not path.is_file():
        return "-"
    match = re.search(r"^currItr = (\d+)", path.read_text(), re.M)
    return match[1] if match else "-"


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def reference(mode, model, controls):
    plain = prepare(mode+"-original", model)
    fresh = prepare(mode+"-trace", model)
    for folder, binary in ((plain, original), (fresh, root/"trace")):
        rc = invoke(folder, [*launch, binary, "-f", "model.inp", "-s", "123"])
        assert rc == 0, (folder, rc)
    rows = read(plain, "stock")
    assert len(rows) == 13 and read(fresh, "trace") == rows
    for t, row in enumerate(rows):
        assert abs(float(row[0])-t*1e-7) < 1e-15 and sum(map(int, row[1:])) == 108
        state = record = "-"
        if t:
            path = fresh/saved.format(t)
            assert int(iteration(path)) == t
            state, record = digest(fresh/rng.format(t)), digest(path)
        controls.writerow([mode, t, *row, state, record])
    return fresh, rows


def compare(mode, model, fresh, direct, step, engine):
    folder = prepare(f"{mode}-{step}-{engine}", model)
    for source, name in ((saved, "restart.dat0"), (rng, "rng_state_0")):
        shutil.copyfile(fresh/source.format(step), folder/name)
    if engine == "rust":
        args = [root/"cargo/debug/nerdss-rs", "-f", "model.inp",
                "--import-cpp", "restart.dat0", "--cpp-rng", "rng_state_0", "--export-cpp", "--out", "rust"]
    else:
        exe = original if engine == "stock" else root/engine
        args = [*launch, exe, "-r", "restart.dat0", "-s", "123"]
    rc = invoke(folder, args)
    rows = read(folder, engine)
    end = 11 if engine == "rust" else 12
    first = rows[0][0] if rows else "-"
    last = rows[-1][0] if rows else "-"
    origin = iteration(folder/"DATA/restart_0.dat")
    state = folder/"DATA/rng_state_0"
    initial = int(digest(state) == digest(folder/"rng_state_0")) if state.is_file() else "-"
    frames = sorted(int(p.stem.split("_")[1]) for p in folder.glob("state_*.gsl"))
    advanced = frames[0] if frames else "-"
    match = "-"
    if frames:
        match = int(digest(folder/rng.format(frames[0])) == digest(fresh/rng.format(step+1)))
    finish = folder/"rust/rng_state"
    final = (folder/rng.format(frames[-1])) if frames else finish
    terminal = int(digest(final) == digest(fresh/rng.format(end))) if final.is_file() else "-"
    suffix = int(rows == direct[step:end+1])
    return [mode, step, engine, rc, origin, initial, first, last, len(rows),
            suffix, advanced, match, terminal]


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    build()
    text = (samples/"uni_reverse.inp").read_text()
    for key, value in (("nItr", 12), ("timeWrite", 1), ("trajWrite", 1)):
        text, n = re.subn(rf"(?m)^\s*{key}\s*=\s*\d+", f"    {key} = {value}", text)
        assert n == 1
    fast = text.replace("rate = 20.12 ", "rate = 3000000 ").replace("rate = 10.", "rate = 5000000")
    assert fast != text
    with (root/"clock.tsv").open("w") as f, (root/"direct.tsv").open("w") as g:
        writer = csv.writer(f, delimiter="\t", lineterminator="\n")
        controls = csv.writer(g, delimiter="\t", lineterminator="\n")
        writer.writerow(("mode step engine exit startup_step startup_rng first_time last_time rows "
                         "suffix first_step first_rng final_rng").split())
        controls.writerow("mode step time U P generator record".split())
        for mode, model in (("stock", text), ("fast", fast)):
            fresh, direct = reference(mode, model, controls)
            g.flush()
            for t in (2, 5, 9):
                for engine in ("stock", "trace", "adjusted", "rust"):
                    row = compare(mode, model, fresh, direct, t, engine)
                    print(*row)
                    writer.writerow(row)
                    f.flush()
