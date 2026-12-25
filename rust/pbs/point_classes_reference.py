"""Capture stock three-class point returns and per-class event counters."""
import csv
import gzip
from pathlib import Path
import subprocess
import sys
import tarfile

from point_mixed_reference import ROOT, CONTROL, add

groups = ("bm", "bp", "mp", "bmp")
seeds = (1, 2, 7, 123)
pairs = dict(b="AB", m="CD", p="EF")
inputs = ["parms.inp", "initial.txt"] + [c+".mol" for c in "ABCDEF"]
reports = ["bound_pair_time.dat", "event_counters_time.dat", "copy_numbers_time.dat",
           "trajectory.xyz", "final_coords.xyz"]


def prepare(folder, active, seed):
    folder.mkdir()
    gui = Path("rust/tests/fixtures/gui")
    header = (gui/"bind.inp").read_text().split("start molecules")[0]
    header = header.replace("restartWrite = 100", "restartWrite = 1")
    header = header.replace("checkPoint = 100", "checkPoint = 1\n    RNGwrite = true")
    header += "start molecules\n"
    positions = [(-31, 0), (-29, 0), (0, -48), (0, -50), (29, -50), (31, -50)]
    data = ""
    for i, (letter, (x, z)) in enumerate(zip("ABCDEF", positions), 1):
        name = letter+".mol"
        text = (gui/"A.mol").read_text().replace("Name = A", "Name = "+letter)
        if letter in "DEF":
            text = text.replace("D = [10,10,10]", "isLipid = true\nD = [2,2,0]")
            text = text.replace("Dr = [0.1,0.1,0.1]", "Dr = [0,0,0]")
        (folder/name).write_text(text)
        header += f"    {letter} : 1\n"
        data += f"ATOM  {i:5} COM    {letter} {i:5}    {x:8.3f}{0.:8.3f}{z:8.3f}\n"
    header += "end molecules\nstart reactions\n"
    for key in active if seed in (1, 2) else active[::-1]:
        a, b = pairs[key]
        header += (f"    {a}(s) + {b}(s) <-> {a}(s!1).{b}(s!1)\n"
                   "    onRate3Dka = 988.19\n    offRatekb = 1e9\n    sigma = 2.0\n"
                   "    norm1 = [0,0,1]\n    norm2 = [0,0,1]\n"
                   "    assocAngles = [nan,nan,nan,nan,nan]\n    bindRadSameCom = 1.1\n\n")
    (folder/"parms.inp").write_text(header+"end reactions\n")
    (folder/"initial.txt").write_text(data)


def capture(active, seed, tar, writer):
    case = f"{active}-{seed}"
    folder = ROOT/case
    prepare(folder, active, seed)
    return capture_prepared(case, folder, seed, tar, writer, inputs, reports, 400)


def capture_prepared(case, folder, seed, tar, writer, inputs, reports, timeout):
    def record(path):
        key = str(path.relative_to(folder))
        digest = add(tar, case, key, path.read_bytes())
        writer.writerow([case, key, digest])
    for f in inputs:
        record(folder/f)
    with (folder/"run.log").open("w") as log:
        try:
            code = subprocess.run([CONTROL/"cpp", "-f", "parms.inp", "-c", "initial.txt", "-s", str(seed)],
                                  cwd=folder, stdout=log, stderr=log, timeout=timeout).returncode
        except subprocess.TimeoutExpired:
            code = "timeout"
    steps = 0
    for t in range(1, 11):
        path = folder/f"RESTARTS/restart{t}.dat"
        rng = folder/f"RESTARTS/rng_state{t}"
        if not path.is_file() or not rng.is_file() or rng.stat().st_size != 5000:
            break
        record(path)
        record(rng)
        steps += 1
    found = 0
    for name in reports:
        path = folder/"DATA"/name
        if path.is_file():
            record(path)
            found += 1
    print(case, code, steps, found)
    return [case, code, steps, found]


def main(active):
    assert active in groups
    passed = 0
    with (ROOT/"status.tsv").open("x") as status, (ROOT/"archive.tsv").open("x") as index, \
            (ROOT/"stock.tar.gz").open("xb") as raw, gzip.GzipFile(fileobj=raw, mode="wb", mtime=0) as gz, \
            tarfile.open(fileobj=gz, mode="w|") as tar:
        writer, trace = [csv.writer(stream, delimiter="\t", lineterminator="\n")
                         for stream in (status, index)]
        writer.writerow(["case", "exit", "steps", "reports"])
        trace.writerow(["case", "file", "sha256"])
        for seed in seeds:
            row = capture(active, seed, tar, trace)
            writer.writerow(row)
            status.flush()
            index.flush()
            passed += row[1:] == [0, 10, len(reports)]
    assert passed == len(seeds)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main(sys.argv[3])
