"""Run the actual additive C++ restart in both layouts for issue 349."""
from hashlib import sha256
import csv
from itertools import product
import shutil
import subprocess

from surface_batches import SHAPE, base
from site_switch import cpp, root, rust
from surface_sequence import run


def coords(folder):
    lines = (folder/"trajectory.xyz").read_text().splitlines()
    headers = [i-1 for i, line in enumerate(lines) if line.startswith("iteration: ")]
    assert headers and headers[0] == 0
    out, mismatches = {}, []
    for start, end in zip(headers, headers[1:]+[len(lines)]):
        n = int(lines[start])
        step = int(lines[start+1].split()[1])
        block = tuple(lines[start+2:end])
        assert all(len(line.split()) == 4 for line in block)
        if len(block) != n:
            mismatches.append(f"{step}:{n}/{len(block)}")
        if step in out:
            assert out[step] == block
        out[step] = block
    return out, ",".join(mismatches) or "-"


def read(folder, foreign):
    data = folder/"DATA" if foreign else folder
    with (data/"copy_numbers_time.dat").open() as f:
        header, *records = csv.reader(f)
    counts = {round(float(row[0])*1e7): tuple(map(int, row[1:])) for row in records}
    xyz, headers = coords(data)
    streams = {}
    for t in range(4, 11):
        path = folder/f"RESTARTS/rng_state{t}"
        if path.exists():
            streams[t] = path.read_bytes()[:4996]
    return header, (counts, xyz, streams), headers


def first(left, right):
    return next((t for t in range(4, 11)
                 if t not in left or t not in right or left[t] != right[t]), "-")


def run_case(work, group, seed):
    source = work/"RESTARTS"
    add = "add-"+group+".inp"
    reference = {}
    for label, program in (("current", cpp), ("old", root/"sphere")):
        folder = work/(group+"-"+label)
        folder.mkdir()
        for file in [*work.glob("*.mol"), work/add]:
            shutil.copy(file, folder)
        shutil.copy(source/"restart3.dat", folder/"restart.dat")
        shutil.copy(source/"rng_state3", folder/"rng_state")
        with (folder/"add.log").open("w") as log:
            try:
                status = subprocess.run([program, "-r", "restart.dat", "-a", add, "-s", str(seed)],
                                        cwd=folder, stdout=log, stderr=log, timeout=35).returncode
            except subprocess.TimeoutExpired:
                status = 124
        reference[label] = status, read(folder, True) if not status else None
    for mode, extra in (("advance", []), ("reuse", ["--serial-add"])):
        name = group+"-"+mode
        run(work, name, [rust, "-f", "model.inp", "-a", add, "--serial-neighbors", *extra,
                         "--import-cpp", source/"restart3.dat", "--cpp-rng", source/"rng_state3",
                         "--out", name])
        header, values, headers = read(work/name, False)
        assert headers == "-"
        assert all(set(range(4, 11)) <= set(v) for v in values)
        for label, (status, data) in reference.items():
            if data is None:
                result = ["missing"]*5
            else:
                columns, actual, reported = data
                result = [int(header == columns), *(first(a, b) for a, b in zip(actual, values)), reported]
            yield [group, mode, label, status, *result,
                   sha256((source/"restart3.dat").read_bytes()).hexdigest(),
                   sha256((source/"rng_state3").read_bytes()).hexdigest()]


def main():
    if not __debug__:
        raise SystemExit("assertions required")
    matched = 0
    with (root/"surface_insertion.tsv").open("w") as f:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        out.writerow("shape case copies seed batch mode reader exit header counts xyz rng xyz_header parent stream".split())
        for (case, copies), seed in product((("held", 1), ("single", 1), ("free", 8)),
                                             (123, 17, 1, 832)):
            work, _ = base(case, copies, seed)
            for group in ("B", "BCD"):
                for row in run_case(work, group, seed):
                    key = [SHAPE, case, copies, seed]
                    out.writerow(key+row)
                    print(*key, *row[:9])
                    f.flush()
                    if row[1] == "reuse" and row[2] == "current":
                        matched += row[3:8] == [0, 1, "-", "-", "-"]
    assert matched == 24, matched


if __name__ == "__main__":
    main()
