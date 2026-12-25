"""Locate the first differing step of mixed CD returns, with single-step controls."""
import csv
import hashlib
import math
import os
from pathlib import Path
import struct
import subprocess
import sys
import zipfile

run = Path(sys.argv[1])
binary = run/"cargo/debug/nerdss-rs"
archive = Path("rust/reports/9vn")
replay = os.getenv("REPLAY") == "1"
tags = ("C", "D")
times = range(4, 11)
tables = ("inputs.tsv", "frames.tsv", "replay.tsv")


def members(base, tag):
    yield "point_add.tsv"
    with (base/"point_add.tsv").open() as report:
        for row in csv.DictReader(report, delimiter="\t"):
            if row["result"] == "continued" and "0" in [row["out_"+s] for s in ("counts", "xyz", "rng")]:
                name = "-".join(row[key] for key in ("case", "seed", "order"))
                paths = ["model.inp", "rates.inp", "c.inp", "d.inp", "resident.inp", "cd.inp",
                         "split/restart.dat", "split/rng_state", "split/restart.rsdat"]
                paths += [s+".mol" for s in "ARCD"]
                for prefix in ("rs", "back/DATA"):
                    paths += [prefix+"/"+s for s in ("trajectory.xyz", "copy_numbers_time.dat", "final_coords.xyz")]
                for t in times:
                    paths += [f"back/RESTARTS/restart{t}.dat", f"back/RESTARTS/rng_state{t}", f"rs/RESTARTS/rng_state{t}"]
                cases.append((tag, name, row))
                for item in paths:
                    yield name+"/"+item


def store_inputs():
    if replay:
        with zipfile.ZipFile(archive/"sources.zip") as z:
            z.extractall(run/"parents")
    else:
        with zipfile.ZipFile(run/"sources.zip", "w") as z:
            for tag in tags:
                base = run.parent/os.environ[tag+"_TRACK_JOB"]
                for item in members(base, tag):
                    z.writestr(zipfile.ZipInfo(tag+"/"+item), (base/item).read_bytes(), zipfile.ZIP_DEFLATED)
        cases.clear()
        with zipfile.ZipFile(run/"sources.zip") as z:
            z.extractall(run/"parents")
    with (run/"inputs.tsv").open("w") as out:
        print("file", "bytes", "sha256", sep="\t", file=out)
        for tag in tags:
            base = run/"parents"/tag
            for item in members(base, tag):
                data = (base/item).read_bytes()
                print(tag+"/"+item, len(data), hashlib.sha256(data).hexdigest(), sep="\t", file=out)
    assert len(cases) == 6


def counts(path):
    values = {}
    with (path/"copy_numbers_time.dat").open() as f:
        rows = csv.reader(f)
        assert next(rows)[-1] == "C(r!1).D(r!1)"
        for t, *cells in rows:
            i = round(float(t)*1e7)
            current = tuple(map(int, cells))
            a, r, c, d, ar, cd = current
            assert a+ar == r+ar == 1 and c+cd == d+cd == 12
            assert values.setdefault(i, current) == current
    return values


def xyz(path):
    lines = (path/"trajectory.xyz").read_text().splitlines()
    data = {}
    for i in range(0, len(lines), 54):
        assert lines[i] == "52"
        t = int(lines[i+1].split()[-1])
        points = lines[i+2:i+54]
        assert "".join(x.split()[0] for x in points[::2]) == "AR"+"C"*12+"D"*12
        assert data.setdefault(t, points) == points
    return data


def differences(left, right):
    ids = sorted(set(i//2 for i, (a,b) in enumerate(zip(left, right)) if a != b))
    distance = max(abs(float(x)-float(y)) for a, b in zip(left, right)
                   for x, y in zip(a.split()[1:], b.split()[1:]))
    return ",".join(map(str, ids)) or "-", f"{distance:.9g}"


def rng(base, step):
    value = (base/f"RESTARTS/rng_state{step}").read_bytes()
    assert len(value) == 5000
    return value[:4996]


def cursor(raw):
    return struct.unpack_from("<I", raw, 4992)[0]


def contacts(restart, cd):
    # One site per molecule. Skip the extra partner row on bound molecules.
    lines = restart.read_bytes().split(b"#All Molecules and coordinates")[1].strip().splitlines()
    assert int(lines[0].split()[0]) == 26
    free = {2: [], 3: []}
    bound = []
    pos = 1
    for i in range(26):
        index, _, _, kind, _ = map(int, lines[pos].split())
        assert index == i and kind == (i if i < 2 else 2 if i < 14 else 3)
        point = tuple(map(float, lines[pos+2].split()))
        busy = int(lines[pos+4].split()[0])
        if kind >= 2 and not busy:
            free[kind].append((i, point))
        if kind == 2 and busy:
            bound.append(f"{i}-{int(lines[pos+5].split()[1])}")
        pos += 15+busy
    assert len(free[2]) == len(free[3]) == 12-cd and len(bound) == cd
    sep, c, d = min((math.dist(x,y), c, d) for c,x in free[2] for d,y in free[3])
    return ",".join(bound) or "-", f"{sep:.12g}", f"{c}-{d}"


def step(folder, name, t):
    edits = ["c.inp", "d.inp", "resident.inp"]
    edits.insert(0 if name.endswith("rate-first") else 3, "rates.inp")
    edits.append("cd.inp")
    args = [binary, "-f", "model.inp", "--serial-neighbors"]
    for edit in edits:
        args.extend(["-a", edit])
    if t == 4:
        snapshot, state = "split/restart.dat", "split/rng_state"
    else:
        snapshot, state = f"back/RESTARTS/restart{t-1}.dat", f"back/RESTARTS/rng_state{t-1}"
    dest = folder/f"step{t}"
    p = subprocess.run([*args, "--import-cpp", snapshot, "--cpp-rng", state, "--until", str(t),
                        "--export-cpp", "--out", dest], cwd=folder, stdout=subprocess.PIPE,
                       stderr=subprocess.STDOUT, timeout=45)
    (folder/f"step{t}.log").write_bytes(p.stdout)
    if p.returncode:
        assert b"overlapping free pair" in p.stdout, (folder, t, p.stdout)
        return None
    return counts(dest)[t], xyz(dest)[t], rng(dest, t), dest/"restart.dat"


def flags(one, two):
    return "".join(str(int(a == b)) for a, b in zip(one, two))


def analyze(tag, name, row):
    folder = run/"parents"/tag/name
    rust, cpp = folder/"rs", folder/"back"
    rc, cc = counts(rust), counts(cpp/"DATA")
    rx, cx = xyz(rust), xyz(cpp/"DATA")
    first = {}
    for t in times:
        rs = rc[t], rx[t], rng(rust, t)
        stock = cc[t], cx[t], rng(cpp, t)
        match = flags(rs, stock)
        for label, ok in zip(("counts", "xyz", "rng"), match):
            if ok == "0":
                first.setdefault(label, t)
        print(tag, name, t, match, rc[t][-1], cc[t][-1], *differences(rx[t], cx[t]),
              cursor(rs[2]), cursor(stock[2]), *contacts(cpp/f"RESTARTS/restart{t}.dat", cc[t][-1]),
              file=frames, sep="\t", flush=True)
        single = step(folder, name, t)
        if single:
            print(tag, name, t, flags(single[:3], rs), flags(single[:3], stock), single[0][-1],
                  *differences(single[1], cx[t]), cursor(single[2]), *contacts(single[3], single[0][-1]),
                  file=steps, sep="\t", flush=True)
        else:
            print(tag, name, t, "overlap", *(["-"]*8), file=steps, sep="\t", flush=True)
    assert row["out_counts"] == str(int("counts" not in first))
    assert row["out_rng"] == str(int("rng" not in first))
    assert row["out_xyz"] == str(int((rust/"final_coords.xyz").read_bytes() == (cpp/"DATA/final_coords.xyz").read_bytes()))
    print(tag, name, first)


cases = []
store_inputs()
with (run/"frames.tsv").open("w") as frames, (run/"replay.tsv").open("w") as steps:
    print("track case iteration same rust_cd cpp_cd changed_ids max_nm rust_cursor cpp_cursor cpp_bonds free_nm nearest".replace(" ", "\t"), file=frames)
    print("track case iteration vs_rust vs_cpp cd changed_ids max_nm cursor bonds free_nm nearest".replace(" ", "\t"), file=steps)
    for case in cases:
        analyze(*case)
if replay:
    for table in tables:
        assert (run/table).read_bytes() == (archive/table).read_bytes(), table
print(len(cases)*len(times), "frame comparisons and import controls")
