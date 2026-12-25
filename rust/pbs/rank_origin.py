"""Replay the exact nonzero single-owner records captured in 9ou."""
import csv
from hashlib import sha256
from pathlib import Path
import subprocess
import sys
from zipfile import ZipFile

work = Path(sys.argv[1])
archive = Path("rust/reports/9ou")
binary = work/"cargo/debug/nerdss-rs"
files = ("copy_numbers_time.dat", "trajectory.xyz", "final_coords.xyz", "rng_state")


def read(folder, name):
    with (folder/name).open() as file:
        return list(csv.reader(file))


def run(folder, name, args, end=11):
    cmd = [binary, "-f", "model.inp", *args, "--export-cpp", "--until", str(end), "--out", name]
    with (folder/(name+".log")).open("w") as f:
        return subprocess.run(cmd, cwd=folder, stdout=f, stderr=f, timeout=45).returncode


def match(folder, left, right, names):
    return int(all((folder/left/key).read_bytes() == (folder/right/key).read_bytes() for key in names))


def measure(mode, step):
    folder = work/mode
    ref = read(folder, "DATA/copy_numbers_time_0.dat")
    start = f"at-{step}"
    incoming = ["--import-cpp", f"frame_{step}.dat", "--cpp-rng", f"state_{step}.gsl"]
    code = run(folder, start, incoming, step)
    key = [mode, step, code]
    if code:
        text = (folder/(start+".log")).read_text().splitlines()
        return [*key, *(["-"]*9), text[0] if text else "no log"]
    saved = folder/start
    cat = read(saved, files[0])
    begin = int(cat == [ref[0], ref[1+step]])
    state = int((saved/files[-1]).read_bytes()[:4996] == (folder/f"state_{step}.gsl").read_bytes()[:4996])
    for name, args in [("direct", incoming), ("native", ["-r", start+"/restart.rsdat"]),
                       ("serial", ["--import-cpp", start+"/restart.dat", "--cpp-rng", start+"/rng_state"])]:
        assert run(folder, name+str(step), args) == 0
    direct = "direct"+str(step)
    counts = read(folder/direct, files[0])
    expected = [ref[0]]+ref[step+1:13]
    assert len(counts) == len(expected)
    times = int([r[0] for r in counts] == [r[0] for r in expected])
    conserved = int(all(sum(map(int, row[1:])) == 108 for row in counts[1:]))
    equal = sum(a == b for a, b in zip(counts[1:], expected[1:]))
    final = int((folder/direct/files[-1]).read_bytes()[:4996] == (folder/"state_11.gsl").read_bytes()[:4996])
    native = match(folder, direct, "native"+str(step), (*files, "restart.rsdat"))
    serial = match(folder, direct, "serial"+str(step), files)
    return [*key, begin, state, len(counts)-1, times, conserved, equal, final, native, serial, "-"]


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    with ZipFile(archive/"rank_inputs.zip") as records:
        records.extractall(work)
    with (archive/"direct.tsv").open() as f:
        for row in csv.DictReader(f, delimiter="\t"):
            if row["step"] == "0":
                continue
            for key, name in (("record", "frame_{}.dat"), ("generator", "state_{}.gsl")):
                path = work/row["mode"]/name.format(row["step"])
                assert sha256(path.read_bytes()).hexdigest() == row[key]
    with (work/"origins.tsv").open("w") as file:
        out = csv.writer(file, delimiter="\t", lineterminator="\n")
        out.writerow(("mode step exit initial rng rows times conserved identical final native serial diagnostic").split())
        for mode in ("stock", "fast"):
            for step in range(1, 12):
                row = measure(mode, step)
                print(*row)
                out.writerow(row)
                file.flush()
