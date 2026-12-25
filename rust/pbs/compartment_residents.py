"""Existing compartment residents can gain one matching passage on restart."""
import csv
from hashlib import sha256
from itertools import product
from math import hypot

from compartment_partners import root, rust, fixture, outputs, prepare, invoke, compare, returned

modes = ("residents", "inside", "outside", "first_y", "first_z", "joint")
seeds = ("1", "2", "7", "17", "123", "832")


def setup(folder, coord, mode):
    assert prepare(folder, coord) == "IBCODA"
    for old, new in (("I", "Z"), ("O", "Y")):
        mol = (fixture/(old+".mol")).read_text()
        (folder/(new+".mol")).write_text(mol.replace("Name = "+old, "Name = "+new))
    groups = {"residents": ("OI",), "inside": ("OZ",), "outside": ("YI",),
              "first_y": ("YI", "OZ"), "first_z": ("OZ", "YI"),
              "joint": ("YI OZ",)}[mode]

    def write(name, pairs, rate, adding=False):
        text = ""
        extra = "".join(c for c in "".join(pairs) if c in "YZ")
        if adding and extra:
            text = "start molecules\n"+"".join("    "+k+" : 0\n" for k in extra)+"end molecules\n"
        text += "start reactions\n"
        for a, b in pairs:
            text += (f"    {a}(x) + compartment() <-> {b}(x) + compartment()\n"
                     f"    onRate3Dka = {rate}\n    offRatekb = {rate}\n")
            if adding:
                text += "    sigma = 0.8\n"
        (folder/(name+".add")).write_text(text+"end reactions\n")

    edits = []
    for index, group in enumerate(groups):
        tag = "add"+str(index)
        write(tag, group.split(), "1e7", True)
        edits.append(tag)
    pairs = " ".join(groups).split()
    write("inactive", pairs[::-1], "0")
    write("active", pairs, "1e7")
    return edits, pairs


def trace(folder, pairs, start, end):
    rows = (folder/"trajectory.xyz").read_text().splitlines()
    result = []
    assert len(rows) == 20*(end-start+1)
    for step in range(start, end+1):
        begin = 20*(step-start)
        assert rows[begin].strip() == "18" and int(rows[begin+1].split()[-1]) == step
        kinds = ""
        for i, origin in enumerate("IBCODA"):
            k = begin + 2 + 3*i
            name, *center = rows[k].split()
            assert all(r.split()[0] == name for r in rows[k:k+3])
            assert name == origin or origin+name in pairs or name+origin in pairs
            r = hypot(*map(float, center))
            assert r <= 24.000002 if name in "BDIZ" else r >= 23.999998
            kinds += name
        result.append(kinds)
    return result


def inspect(path, step, extra):
    raw = (path/"restart.rsdat").read_text().splitlines()
    saved = list(map(int, raw[1].split()))
    assert saved[1:3] == [step, 6] and saved[4] == 6
    assert [int(r.split()[0]) for r in raw[3:9]] == list(range(6))
    tx = (path/"restart.dat").read_text().split(" TX1 ")[1].splitlines()[0].split()
    assert len(tx) == 15+6*extra and int(tx[2]) == 4+2*extra
    assert tx[3::3] == tx[4::3] == ["x","x","q","q"]+["x","x"]*extra
    assert list(map(float, tx[5::3])) == [1.,1.,.7,.7]+[.8,.8]*extra
    return saved[5], raw[2:9]


def trial(coord, mode, seed, writer, paths):
    key = coord, mode, seed
    folder = root/"-".join(key)
    edits, extra = setup(folder, coord, mode)
    n = len(edits)
    sequence = edits+["inactive", "active"]

    def launch(tag, source, prefix, end, stage=None):
        cmd = [rust, "-f", "model.inp", "--export-cpp", "--until", str(end), "--out", tag]
        for k in sequence[:prefix]:
            cmd += ["-a", k+".add"]
        if source is None:
            cmd.extend(["-s", seed, "-c", "coords"])
        elif stage is not None:
            cmd.extend(["--import-cpp", source+"/restart.dat", "--cpp-rng", source+"/rng_state",
                        "--cpp-stage", str(stage)])
        else:
            cmd.extend(["-r", source+"/restart.rsdat"])
        code = invoke(folder, tag, cmd)
        if code:
            print(key, tag, (folder/(tag+".log")).read_text()[-300:])
        return code

    first = "parent"
    for i, (tag, prefix, end) in enumerate([
            ("parent", 0, 1), ("half", 1, 1), ("added", n, 1), ("three", n, 3),
            ("pause", n+1, 3), ("six", n+1, 6), ("open", n+2, 6), ("last", n+2, 10)]):
        assert launch(tag, first if i else None, prefix, end) == 0
        first = tag
    bonds, old = inspect(folder/"parent", 1, 0)
    assert inspect(folder/"added", 1, len(extra)) == (bonds, old)
    assert inspect(folder/"pause", 3, len(extra)) == inspect(folder/"three", 3, len(extra))
    assert inspect(folder/"open", 6, len(extra)) == inspect(folder/"six", 6, len(extra))
    assert launch("start", "added", n, 10) == launch("hold", "pause", n+1, 10) == 0
    pairs = ["AB","CD",*extra]
    history = []
    for label, start, end in [("parent",0,1), ("three",1,3), ("six",3,6), ("last",6,10)]:
        rows = trace(folder/label, pairs, start, end)
        if history:
            assert history[-1] == rows[0]
            rows = rows[1:]
        history += rows
    for t, row in enumerate(history):
        if 4 <= t <= 6:
            assert all(row[i] == history[3][i] for i in (0,3))
        paths.writerow([*key, t, row])
    decisions = []
    for source, written, count, end, expected in [
            ("parent", 0, n, 3, "three"), ("half", 1, n, 3, "three"),
            ("added", n, n, 3, "three"), ("three", n, n+1, 6, "six"),
            ("pause", n+1, n+1, 6, "six"), ("six", n+1, n+2, 10, "last"),
            ("open", n+2, n+2, 10, "last")]:
        for tag, stage in (("n-"+source, None), ("s-"+source, written)):
            code = launch(tag, source, count, end, stage)
            decision = "exit-"+str(code) if code else compare(folder/tag, folder/expected)
            if stage is None:
                assert not code
                assert (folder/tag/"restart.rsdat").read_bytes() == (folder/expected/"restart.rsdat").read_bytes()
            decisions.append(decision)
    back = [returned(folder, src, tail, t, seed, True)
            for src, tail, t in [("added", "start", 1), ("pause", "hold", 3), ("open", "last", 6)]]
    writer.writerow([*key, bonds, *decisions, *back,
                     *(sha256((folder/"last"/name).read_bytes()).hexdigest() for name in outputs)])
    print(*key, *decisions, *back)
    return int(any(d != "ok" for d in decisions+back))


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    failures = 0
    with (root/"returns.tsv").open("w") as out, (root/"history.tsv").open("w") as paths:
        writer, frames = [csv.writer(stream, delimiter="\t", lineterminator="\n") for stream in (out, paths)]
        writer.writerow(["setup", "mode", "seed", "bonds",
                         *(p+"_"+c for c in ("parent","half","added","three","pause","six","open") for p in ("n","s")),
                         "cpp_1", "cpp_3", "cpp_6", *outputs])
        frames.writerow(["setup", "mode", "seed", "step", "kinds"])
        for coord, mode, seed in product(("cross", "close"), modes, seeds):
            failures += trial(coord, mode, seed, writer, frames)
            for stream in (out, paths):
                stream.flush()
    raise SystemExit(int(failures != 0))
