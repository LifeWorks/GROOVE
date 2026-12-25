"""Two independent spherical passages with or without nontransmitting partners."""
import csv
from hashlib import sha256
from itertools import product
from math import hypot
import os
from pathlib import Path
import shutil
import subprocess

from site_switch import cpp, root, rust

fixture = Path("rust/tests/fixtures/compartment/partners")
outputs = ("copy_numbers_time.dat", "observables_time.dat", "trajectory.xyz",
           "final_coords.xyz", "rng_state")
other = dict(zip("ABCDIO", "BADCIO"))


def prepare(folder, setup):
    order = setup if setup in ("BCDA", "ADCB") else "IBCODA"
    folder.mkdir()
    for name in order:
        shutil.copy(fixture/(name+".mol"), folder)
    for tag in ("open", "stop", "release"):
        shutil.copy(fixture/(tag+".add"), folder)
    text = (folder/"open.add").read_text()
    sections = text.split("    A(x)")
    assert len(sections) == 2 and "C(q)" in sections[0]
    (folder/"select.add").write_text(sections[0].replace("onRate3Dka = 1e7", "onRate3Dka = 0") +
                                     "    A(x)" + sections[1].replace("offRatekb = 1e7", "offRatekb = 0"))
    model = (fixture/"model.inp").read_text()
    coords = (fixture/("close.txt" if setup == "close" else "cross.txt")).read_text()
    if order != "IBCODA":
        prefix, block = model.split("start molecules\n")
        block = block.split("start reactions\n")[1]
        ab = block[block.index("    A(x)"):block.index("    A(y)")]
        cd = block[block.index("    C(q)"):]
        model = (prefix + "start molecules\n" + "".join(f"    {n} : 1\n" for n in order)
                 + "end molecules\nstart reactions\n" + ab + cd)
        lines = {r[17:21].strip(): r for r in coords.splitlines()}
        coords = "".join(f"ATOM  {i:5d} COM  {n:4} {i:4d}    {lines[n][30:]}\n"
                         for i, n in enumerate(order, 1))
    (folder/"model.inp").write_text(model)
    (folder/"coords").write_text(coords)
    return order


def invoke(folder, tag, cmd):
    with (folder/(tag+".log")).open("w") as log:
        return subprocess.run(cmd, cwd=folder, stdout=log, stderr=log, timeout=45).returncode


def compare(a, b):
    return next((f for f in outputs if (a/f).read_bytes() != (b/f).read_bytes()), "ok")


def trace(folder, order, start, end):
    lines = (folder/"trajectory.xyz").read_text().splitlines()
    stride = 2+3*len(order)
    assert len(lines) == stride*(end-start+1)
    history = []
    for t in range(start, end+1):
        base = (t-start)*stride
        assert int(lines[base]) == stride-2
        assert int(lines[base+1].split()[-1]) == t
        kinds = ""
        for i, original in enumerate(order):
            k = base+2+3*i
            name, *point = lines[k].split()
            assert name in (original, other[original])
            assert all(s.split()[0] == name for s in lines[k:k+3])
            r = hypot(*map(float, point))
            assert r <= 24.000002 if name in "BDI" else r >= 23.999998
            kinds += name
        history.append(kinds)
    return history


def returned(folder, source, tail, cut, seed, labeled):
    back = folder/("back-"+source)
    back.mkdir()
    for name in ("restart.dat", "rng_state"):
        shutil.copy(folder/source/name, back)
    rc = invoke(back, "cpp", [cpp, "-r", "restart.dat", "-s", seed])
    if rc:
        return "exit-"+str(rc)
    for name in outputs[:2]:
        expected = list(csv.reader((folder/tail/name).read_text().splitlines()))
        actual = back/"DATA"/name
        if not actual.is_file():
            if name == "observables_time.dat" and not labeled and not expected:
                continue
            return "missing-"+name
        rows = list(csv.reader(actual.read_text().splitlines()))
        if name == "observables_time.dat":
            # The serial continuation omits the observable header and
            # reports only new steps. Counts include the saved instant.
            expected = expected[2:]
        if rows not in (expected, expected+expected[-1:]):
            return name
    xyz = (folder/tail/"trajectory.xyz").read_bytes().splitlines()
    width = int(xyz[0])+2
    assert len(xyz) == (11-cut)*width
    xyz = xyz[width:]
    other_xyz = (back/"DATA/trajectory.xyz").read_bytes().splitlines()
    if other_xyz not in (xyz, xyz+xyz[-width:]):
        return "trajectory"
    if (back/"DATA/final_coords.xyz").read_bytes() != (folder/tail/"final_coords.xyz").read_bytes():
        return "final"
    for i in range(cut+1, 11):
        state = f"RESTARTS/rng_state{i}"
        if (back/state).read_bytes()[:4996] != (folder/tail/state).read_bytes()[:4996]:
            return "rng-"+str(i)
    return "ok"


def run(setup, mode, seed):
    folder = root/f"{setup}-{mode}-{seed}"
    order = prepare(folder, setup)
    start = ["-s", seed, "-c", "coords"]
    args = ["-f", "model.inp"]
    edits = ["stop", "select" if mode == "select" else "open"]
    if mode == "release":
        edits.append("release")

    def solve(tag, origin, end, prefix=None, serial=False):
        cmd = [rust, *args, "--out", tag, "--until", str(end), "--export-cpp"]
        for edit in edits[:prefix]:
            cmd.extend(["-a", edit+".add"])
        if origin is None:
            cmd.extend(start)
        elif origin == "cpp":
            cmd.extend(["--import-cpp", "RESTARTS/restart1.dat", "--cpp-rng", "RESTARTS/rng_state1",
                        "--cpp-stage", "0"])
        elif serial:
            cmd.extend(["--import-cpp", origin+"/restart.dat", "--cpp-rng", origin+"/rng_state"])
        else:
            cmd.extend(["-r", origin+"/restart.rsdat"])
        status = invoke(folder, tag, cmd)
        if origin == "cpp" or serial:
            return status
        assert not status, (folder, tag, status)
        return 0

    def inspect(tag, step):
        saved = (folder/tag/"restart.rsdat").read_text().splitlines()
        assert saved[0].split()[1] in ("17", "46")
        _, t, n, _, next_id, bonds, *_ = map(int, saved[1].split())
        assert n == next_id == len(order) and t == step
        tx = (folder/tag/"restart.dat").read_text().split(" TX1 ")[1].splitlines()[0].split()
        assert len(tx) == 15 and tx[2] == "4" and tx[3::3] == tx[4::3] == ["x", "x", "q", "q"]
        return bonds

    solve("one", None, 1, 0)
    solve("off", "one", 3, 1)
    solve("edit", "off", 3)
    solve("direct", "off", 10)
    solve("staged", "edit", 10)
    solve("cut", "edit", 6)
    solve("tail", "cut", 10)
    marks = [inspect(tag, step) for tag, step in (("one",1), ("off",3), ("edit",3),
                                                  ("cut",6), ("tail",10))]
    assert marks[1] == marks[2]
    if mode == "release":
        assert marks[3:] == [0, 0]
    assert compare(folder/"staged", folder/"direct") == "ok"
    for tag in ("staged", "tail"):
        assert (folder/tag/"restart.rsdat").read_bytes() == (folder/"direct/restart.rsdat").read_bytes()
    states = trace(folder/"one", order, 0, 1)
    assert states[0] == order
    off = trace(folder/"off", order, 1, 3)
    assert off == [states[-1]]*3
    after = trace(folder/"direct", order, 3, 10)
    assert after[0] == off[-1]
    assert trace(folder/"tail", order, 6, 10) == after[3:]
    complete = states + off[1:] + after[1:]
    movement = {name: 0 for name in "ABCD"}
    for i, (before, now) in enumerate(zip(complete, complete[1:])):
        for a, b in zip(before, now):
            if a != b:
                assert other[a] == b
                if mode == "select" and i >= 3:
                    assert a in "AD"
                movement[a] += 1
    serial = []
    for stage, ref, n, prefix in (("one", "off", 3, 1), ("off", "direct", 10, None),
                                   ("edit", "direct", 10, None), ("cut", "tail", 10, None)):
        tag = "read-"+stage
        rc = solve(tag, stage, n, prefix, True)
        serial.append("import" if rc else compare(folder/tag, folder/ref))
    incoming = "resident"
    if len(order) == 4:
        rc = invoke(folder, "cpp", [cpp, *args, *start])
        if rc:
            incoming = "exit-"+str(rc)
        elif solve("incoming", "cpp", 3, 1):
            incoming = "import"
        else:
            incoming = compare(folder/"incoming", folder/"off")
    back = [returned(folder, a, b, t, seed, len(order)==6)
            for a, b, t in (("edit","direct",3), ("cut","tail",6))]
    return [order, *marks, *movement.values(), "".join(complete), 2, *serial, incoming, *back,
            *(sha256((folder/"direct"/f).read_bytes()).hexdigest() for f in outputs)]


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    family = os.environ["COMPARTMENT_SET"]
    assert family in ("paired", "resident")
    cases = ("BCDA", "ADCB") if family == "paired" else ("cross", "close")
    modes = ("open", "select") if family == "paired" else ("open", "select", "release")
    with (root/"compartment_partners.tsv").open("w") as out:
        w = csv.writer(out, delimiter="\t", lineterminator="\n")
        w.writerow("setup mode seed order one off edit cut tail A B C D states native s1 s2 s3 s6 inbound back3 back6 counts labels xyz final rng".split())
        for params in product(cases, modes, ("1","2","7","17","123","832")):
            print(*params, flush=True)
            row = run(*params)
            w.writerow([*params, *row])
            out.flush()
            print(*row[:19], flush=True)
