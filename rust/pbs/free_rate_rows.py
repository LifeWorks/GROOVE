"""Original grouped unimolecular reactions on the existing site and trimer inputs."""
import csv
from pathlib import Path
import shutil
import subprocess
import os

from site_switch import root, fixture, cpp, rust, exchange
from wide_states import prepare, first

SEED = 17
Y = "A(y~U) -> A(y~P)\n    rate = 1e10\n"
ZERO = "A(x~U) -> A(x~P)\n    rate = 0\n"
GUARD = "A(x~U,y~U) -> A(x~P,y~U)\n    rate = 1e10\n"
OTHER = "A(x~U,y~P) -> A(x~P,y~P)\n    rate = 1e10\n"
CASES = {"last_zero": GUARD + Y + ZERO,
         "last_guard": ZERO + Y + GUARD,
         "disjoint": GUARD.replace("1e10", "0") + OTHER + Y,
         "rigid": None}


def execute(d, name, cmd):
    with (d/(name+".log")).open("w") as out:
        code = subprocess.run(cmd, cwd=d, stdout=out, stderr=out, timeout=45).returncode
    if code:
        print(d.name, name, code, (d/(name+".log")).read_text()[-300:])
    return code


def counts(path):
    with (path/"copy_numbers_time.dat").open() as stream:
        rows = list(csv.reader(stream))[1:]
    return [tuple(map(int, r[1:])) for r in rows]


def poses(path, width):
    rows = (path/"trajectory.xyz").read_bytes().splitlines()
    assert len(rows) in (11*width, 12*width)
    return [rows[i+2:i+width] for i in range(0, 11*width, width)]


def run(name, rules):
    d = root/name
    d.mkdir()
    if rules is None:
        prepare(d, 4, "free")
        path = d/"model.inp"
        text = path.read_text()
        assert GUARD in text
        text = text.replace(GUARD, OTHER.replace("1e10", "0"))
        path.write_text(text.replace("start reactions", "start reactions\n" + GUARD))
        start, options, width = ["-c","coords"], ["--serial-neighbors"], 12
    else:
        shutil.copy(fixture/"A.mol", d)
        head = (fixture/"conditional.inp").read_text().split("start reactions")[0]
        (d/"model.inp").write_text(head + "start reactions\n" + rules + "end reactions\n")
        start, options, width = [], [], 5
    args = ["-f","model.inp","-s",str(SEED),*start]
    original = execute(d, "original", [cpp, *args])
    assert original == 0
    stock = counts(d/"DATA")[:11]
    print(name, "stock", stock[:3])
    assert len(stock) == 11
    if rules is not None:
        expected = {"last_zero": [(1,0,0,1),(1,0,0,1)],
                    "last_guard": [(0,1,1,0),(0,1,0,1)],
                    "disjoint": [(1,0,0,1),(0,1,0,1)]}
        assert stock[1:3] == expected[name]
    if rules is None:
        assert stock[1][5] == 2
    result = execute(d, "rust", [rust, *args, *options, "--out","rs","--export-cpp"])
    row = [name, original, result, ",".join(map(str,stock[1])), ",".join(map(str,stock[2]))]
    if result:
        return row + ["-"]*7
    own = counts(d/"rs")
    a, b = poses(d/"DATA", width), poses(d/"rs", width)
    mt = all((d/f"RESTARTS/rng_state{i}").read_bytes()[:4996] ==
             (d/f"rs/RESTARTS/rng_state{i}").read_bytes()[:4996] for i in range(1, 11))
    split = exchange(d, SEED, start, options, step=1)
    more = execute(d,"alone",[rust,"-r","RESTARTS/restart1.dat","--cpp-rng",
                                "RESTARTS/rng_state1",*options,"--out","alone"])
    valid = (more == 0 and counts(d/"alone") == stock[1:] and
             (d/"alone/final_coords.xyz").read_bytes() == (d/"rs/final_coords.xyz").read_bytes() and
             all((d/f"alone/RESTARTS/rng_state{i}").read_bytes()[:4996] ==
                 (d/f"RESTARTS/rng_state{i}").read_bytes()[:4996] for i in range(2,11)))
    return row + [int(stock == own), int(a == b), int(mt), *split, int(valid)]


with (root/"grouped.tsv").open("w") as out:
    writer = csv.writer(out, delimiter="\t", lineterminator="\n")
    writer.writerow("model cpp rust step1 step2 counts xyz mt native import return standalone".split())
    results = []
    for case, rows in CASES.items():
        row = run(case, rows)
        writer.writerow(row)
        print(*row)
        out.flush()
        results.append(row)
    if os.getenv("BASELINE") == "1":
        assert all(r[2] != 0 for r in results)
        for label in CASES:
            text = (root/label/"rust.log").read_text()
            assert ("competing state changes" if label.startswith("last_")
                    else "alternative conditions on one state") in text
    else:
        assert all(r[2] == 0 and r[5:] == [1]*7 for r in results)
