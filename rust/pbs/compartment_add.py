"""Add two same-side contacts and a third independent compartment passage."""
import csv
from hashlib import sha256
from itertools import product
from math import hypot
import os
import shutil

from compartment_partners import root, rust, cpp, fixture, outputs, prepare, compare, invoke, returned

MATES = dict(zip("ABCDEFIOJT", "BADCFEIOJT"))
CUTS = ("parent", "off", "first", "both", "active", "three", "paused", "six")


def trace(folder, order, start, end):
    data = (folder/"trajectory.xyz").read_text().splitlines()
    width = len(order)*3+2
    assert len(data) == (end-start+1)*width
    result = []
    for step in range(start, end+1):
        frame = (step-start)*width
        assert int(data[frame]) == width-2 and int(data[frame+1].split()[-1]) == step
        kinds = ""
        for i, before in enumerate(order):
            index = frame+2+3*i
            name, *point = data[index].split()
            assert name in (before, MATES[before])
            assert all(r.split()[0] == name for r in data[index:index+3])
            radius = hypot(*map(float, point))
            assert radius <= 24.000002 if name in "BDFIJ" else radius >= 23.999998
            kinds += name
        result.append(kinds)
    return result


def inspect(folder, count, step, routes):
    lines = (folder/"restart.rsdat").read_text().splitlines()
    assert lines[0].split()[1] in ("17", "46")
    _, time, pop, _, next_id, bonds, *_ = map(int, lines[1].split())
    assert time == step and pop == next_id == count
    assert [int(r.split()[0]) for r in lines[3:3+pop]] == list(range(pop))
    tx = (folder/"restart.dat").read_text().split(" TX1 ")[1].splitlines()[0].split()
    names = ["x", "x", "q", "q", "x", "x"][:2*routes]
    assert len(tx) == 3+6*routes and int(tx[2]) == 2*routes
    assert tx[3::3] == tx[4::3] == names
    assert list(map(float, tx[5::3])) == [1., 1., .7, .7, .9, .9][:2*routes]
    return bonds


def run(key, out):
    setup, first, seed = key
    folder = root/"-".join(key)
    order = prepare(folder, setup)
    for k in "JTEF":
        shutil.copy(fixture/(k+".mol"), folder)
    exterior = os.environ.get("PASSAGE_EXTERIOR", "0") == "1"
    types = {"residents": "JT", "passage": "EE" if exterior else "FF"}
    second = next(k for k in types if k != first)
    edits = ("stop", first, second, "open", "third_stop")
    for name in (*types, "third_stop"):
        shutil.copy(fixture/(name+".add"), folder)
    if exterior:
        passage = folder/"passage.add"
        text = passage.read_text()
        assert text.count("F : 2") == text.count("E : 0") == 1
        passage.write_text(text.replace("F : 2", "F : 0").replace("E : 0", "E : 2"))
    model = ["-f", "model.inp"]
    args = ["-s", seed, "-c", "coords"]

    def solve(tag, src, count, end, writer=None):
        cmd = [rust, *model, "--until", str(end), "--export-cpp", "--out", tag]
        for update in edits[:count]:
            cmd.extend(["-a", update+".add"])
        if src is None:
            cmd += args
        elif writer is None:
            cmd += ["-r", src+"/restart.rsdat"]
        else:
            files = (("RESTARTS/restart1.dat", "RESTARTS/rng_state1") if src == "cpp" else
                     (src+"/restart.dat", src+"/rng_state"))
            cmd += ["--import-cpp", files[0], "--cpp-rng", files[1], "--cpp-stage", str(writer)]
        rc = invoke(folder, tag, cmd)
        if rc:
            print(tag, (folder/(tag+".log")).read_text().splitlines()[-1], flush=True)
            assert writer is not None, (key, tag)
        return "exit-"+str(rc) if rc else "ok"

    solve("parent", None, 0, 1)
    solve("off", "parent", 1, 1)
    solve("first", "off", 2, 1)
    solve("both", "first", 3, 1)
    solve("active", "both", 4, 1)
    solve("three", "parent", 4, 3)
    solve("paused", "three", 5, 3)
    solve("direct", "three", 5, 10)
    solve("six", "paused", 5, 6)
    solve("tail", "six", 5, 10)
    n = len(order)
    marks = [inspect(folder/tag, pop, t, routes) for tag, pop, t, routes in zip(CUTS,
             (n, n, n+2, n+4, n+4, n+4, n+4, n+4), (1, 1, 1, 1, 1, 3, 3, 6),
             (2, 2, 2+int(first == "passage"), 3, 3, 3, 3, 3))]
    assert len(set(marks[:5])) == 1 and marks[5] == marks[6]
    assert (folder/"tail/restart.rsdat").read_bytes() == (folder/"direct/restart.rsdat").read_bytes()
    before, at = trace(folder/"parent", order, 0, 1)
    assert before == order
    new = order+types[first]+types[second]
    series = trace(folder/"three", new, 1, 3)
    assert series[0] == at+types[first]+types[second]
    late = trace(folder/"direct", new, 3, 10)
    assert late[0] == series[-1] and trace(folder/"tail", new, 6, 10) == late[3:]
    history = series+late[1:]
    totals = [0]*6
    for t, now in enumerate(history, 1):
        if t > 1:
            for a, b in zip(history[t-2], now):
                if a != b:
                    assert MATES[a] == b and (t <= 3 or a not in "EF")
                    totals[ord(a)-ord("A")] += 1
        out.writerow([*key, t, now])
    verdicts = []
    for src, writer, length, end, dest in zip(CUTS, (0, 1, 2, 3, 4, 4, 5, 5),
            (4, 4, 4, 4, 4, 5, 5, 5), (3, 3, 3, 3, 3, 10, 10, 10),
            ("three",)*5+("direct", "direct", "tail")):
        for prefix, stage in (("n", None), ("s", writer)):
            tag = prefix+src
            status = solve(tag, src, length, end, stage)
            if status == "ok":
                status = compare(folder/tag, folder/dest)
                if prefix == "n":
                    assert (folder/tag/"restart.rsdat").read_bytes() == (folder/dest/"restart.rsdat").read_bytes()
            verdicts.append(status)
    incoming = "resident"
    if n == 4:
        rc = invoke(folder, "cpp", [cpp, *model, *args])
        incoming = "cpp-"+str(rc) if rc else solve("incoming", "cpp", 4, 3, 0)
        if incoming == "ok":
            incoming = compare(folder/"incoming", folder/"three")
    back = [returned(folder, src, dest, step, seed, True)
            for src, dest, step in (("paused", "direct", 3), ("six", "tail", 6))]
    return [order, new, *marks, *totals, *verdicts, incoming, *back,
            *(sha256((folder/"direct"/f).read_bytes()).hexdigest() for f in outputs)]


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    with (root/"batches.tsv").open("w") as file, (root/"history.tsv").open("w") as history:
        rows = csv.writer(file, delimiter="\t", lineterminator="\n")
        steps = csv.writer(history, delimiter="\t", lineterminator="\n")
        keys = ["setup", "first", "seed"]
        rows.writerow(keys+["parent_order", "new_order"]+["bonds_"+p for p in CUTS]+list("ABCDEF")
                      +[p+tag for tag in CUTS for p in "ns"]+" original back3 back6 copies obs xyz last rng".split())
        steps.writerow(keys+["step", "kinds"])
        for params in product(("BCDA", "ADCB", "cross", "close"), ("residents", "passage"),
                              ("1", "2", "7", "17", "123", "832")):
            print(*params, flush=True)
            data = run(params, steps)
            rows.writerow([*params, *data])
            file.flush()
            history.flush()
            print(*data[:35], flush=True)
