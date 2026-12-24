"""Append catalytic partners in a live point model, changing rates between additions."""
import csv
from hashlib import sha256
from itertools import product
import os
from pathlib import Path
import shutil
import subprocess

from shared_points import prepare as starting_pair
from site_switch import cpp, root, rust

SEEDS = (1, 17, 123, 832)
MODES = ("E", "free", "F", "G")


def prepare(d, action, shape, order, mode, volume="wide"):
    starting_pair(d, action, shape, 0, "E", "E")
    header, rows = (d / "model.inp").read_text().split("start reactions\n")
    header = header.replace("    F : 1\n", "")
    assert volume in ("wide", "slow", "crowded")
    width, radius = (70, 45) if volume == "wide" else (7, 4.5)
    header = header.replace("[144.22,144.22,144.22]", f"[{width},{width},{width}]")
    header = header.replace("sphereR = 100", f"sphereR = {radius}")
    if volume == "slow":
        for name in ("E", "F", "S"):
            path = d / (name + ".mol")
            text = path.read_text()
            assert "[10.0,10.0,10.0]" in text
            path.write_text(text.replace("[10.0,10.0,10.0]", "[0.1,0.1,0.1]"))
    free, old, new = rows.removesuffix("end reactions\n").strip("\n").split("\n\n")
    old = old.replace("kcat = 1e9", "kcat = 1e-12")
    assert "kcat = 1e-12" in old and "    rate = 0" in free
    (d / "model.inp").write_text(header + "start reactions\n" + "\n".join((free, old)) + "\nend reactions\n")
    points = (d / "coords").read_text().splitlines()
    (d / "coords").write_text("\n".join(points[:2]) + "\n")
    template = (d / "E.mol").read_text()
    (d / "G.mol").write_text(template.replace("= E", "= G"))

    def write(file, body, kind=None):
        species = f"start molecules\n{kind}:14\nend molecules\n" if kind else ""
        (d / file).write_text(species + "start reactions\n" + body + "\nend reactions\n")

    write("pause", old.splitlines()[0] + "\n    kcat = 1e-11")
    # The new product uses reversed endpoints and the same action label.
    new = new.replace("offRatekb = 1e9", "offRatekb = 0").replace("kcat = 0", "kcat = 1e9")
    write("first", new.replace("onRate3Dka = 1e8", "onRate3Dka = 0"), "F")
    late = old.replace("E(kin", "G(kin").replace("kcat = 1e-12", "kcat = 1e9")
    if mode != "G":
        late = late.replace("onRate3Dka = 1e8", "onRate3Dka = 0")
    write("second", late, "G")
    write("release", "\n".join([
        new.splitlines()[0], f"onRate3Dka={1e8 if mode == 'F' else 0:.0f}", "offRatekb=0", "kcat=1e9",
        free.splitlines()[0], f"rate={1e9 if mode == 'free' else 0:.0f}",
        old.splitlines()[0], "onRate3Dka=0", f"offRatekb={0 if mode == 'E' else 1e9:.0f}",
        f"kcat={1e9 if mode == 'E' else 0:.0f}",
    ]))
    names = ["first", "pause"] if order == "add" else ["pause", "first"]
    return [*names, "release", "second"]


def data(path):
    return path.read_bytes()


def table(path):
    with path.open() as f:
        return list(csv.reader(f))


def trace(folder, action):
    rows = table(folder / "copy_numbers_time.dat")
    labels = table(folder / "observables_time.dat")
    assert labels[0] == ["Time (s)", "bound", "changed"]
    counts = []
    history = []
    for time, *values in rows[1:]:
        u, *others = map(int, values)
        p = others.pop(0) if action == "change" else 0
        n = len(others) // 2
        unbound, bonds = others[:n], others[n:]
        assert len(bonds) == n and sum(bonds) <= 1
        assert [x+y for x, y in zip(unbound, bonds)] == [1] + [14]*(n-1)
        live = u + p + sum(bonds)
        assert live == 1 if action == "change" else live in (0, 1)
        counts.append([time, str(sum(bonds)), str(p if action == "change" else live)])
        history.append("EFG"[bonds.index(1)] if sum(bonds) else "." if u else "X")
    assert labels[1:] == counts, (folder, labels, counts)
    return "".join(history)


def invoke(folder, name, args):
    with (folder / (name + ".log")).open("w") as log:
        return subprocess.run(args, cwd=folder, stdout=log, stderr=log, timeout=45).returncode


def run(d, shape, action, order, mode, seed):
    edits = prepare(d, action, shape, order, mode, os.environ["GRID_CASE"])
    ref = cpp if shape == "box" else root / "sphere"
    initial = ["-f", "model.inp", "-s", str(seed), "-c", "coords"]

    def launch(label, stop, n, parent=None, serial=False):
        if parent is None:
            args = initial
        elif parent == "stock":
            args = ["-f", "model.inp", "--import-cpp", "RESTARTS/restart1.dat", "--cpp-rng", "RESTARTS/rng_state1"]
        elif serial:
            args = ["-f", "model.inp", "--import-cpp", parent + "/restart.dat", "--cpp-rng", parent + "/rng_state"]
        else:
            args = ["-f", "model.inp", "-r", parent + "/restart.rsdat"]
        cmd = [rust, *args, "--serial-neighbors", "--out", label, "--until", str(stop), "--export-cpp"]
        for path in edits[:n]:
            cmd += ["-a", path]
        assert invoke(d, label, cmd) == 0, (d, label)

    def compare(a, b):
        for name in ("copy_numbers_time.dat", "observables_time.dat", "trajectory.xyz", "final_coords.xyz", "rng_state"):
            assert data(d/a/name) == data(d/b/name), (d, a, b, name)

    launch("bound", 1, 0)
    launch("early", 1, 1, "bound")
    launch("held", 3, 2, "early")
    launch("combined", 3, 2, "bound")
    launch("from_base", 3, 2, "bound", True)
    launch("from_early", 3, 2, "early", True)
    for key in ("combined", "from_base", "from_early"):
        compare("held", key)
    assert data(d/"held/restart.rsdat") == data(d/"combined/restart.rsdat")
    assert trace(d/"held", action) == "EEE"
    launch("active", 5, 3, "held")
    launch("read_active", 5, 3, "held", True)
    compare("active", "read_active")
    launch("full", 10, 4, "active")
    launch("added", 5, 4, "active")
    launch("staged", 10, 4, "added")
    launch("from_first", 10, 4, "active", True)
    launch("from_second", 10, 4, "added", True)
    launch("cut", 7, 4, "added")
    launch("native", 10, 4, "cut")
    launch("imported", 10, 4, "cut", True)
    for key in ("staged", "from_first", "from_second"):
        compare("full", key)
    compare("native", "imported")
    final = data(d/"full/restart.rsdat")
    for label in ("staged", "native"):
        assert data(d/label/"restart.rsdat") == final
    first = trace(d/"active", action)
    last = trace(d/"full", action)
    assert first[0] == "E" and first[-1] == last[0]
    path = first + last[1:]
    if "X" in path:
        assert path.endswith("X" * path.count("X"))
        assert path[path.index("X")-1] == ("." if mode == "free" else mode), (d, path)
    # Compare independent C++ input and output directions separately.
    source = invoke(d, "stock", [ref, *initial])
    front = 0
    if source == 0:
        launch("cpp_parent", 3, 2, "stock")
        front = int(all(data(d/"held"/file) == data(d/"cpp_parent"/file)
                        for file in ("trajectory.xyz", "copy_numbers_time.dat", "observables_time.dat", "rng_state")))
    ret = d / "back"
    ret.mkdir()
    for file in ("restart.dat", "rng_state"):
        shutil.copy(d/"added"/file, ret)
    status = invoke(ret, "return", [ref, "-r", "restart.dat", "-s", str(seed)])
    result = ["-"]*4
    if status == 0:
        def equal(name, skip_first=False):
            expected = table(d/"full"/name)
            actual = table(ret/"DATA"/name)
            if skip_first:
                expected = expected[2:]
            if len(actual) == len(expected) + 1 and actual[-1] == actual[-2]:
                actual.pop()
            return int(actual == expected)
        result = [equal("copy_numbers_time.dat"), equal("observables_time.dat", True),
                  int(data(d/"full/final_coords.xyz") == data(ret/"DATA/final_coords.xyz")),
                  int(all(data(d/f"full/RESTARTS/rng_state{i}")[:4996] == data(ret/f"RESTARTS/rng_state{i}")[:4996]
                          for i in range(6, 11)))]
    return [path, data(d/"added/restart.rsdat").split()[1].decode(), sha256(final).hexdigest(),
            source, front, status, *result]


def main(shape):
    assert shape in ("box", "sphere") and __debug__
    failed = 0
    with (root/"partner_add.tsv").open("w") as f:
        writer = csv.writer(f, delimiter="\t", lineterminator="\n")
        writer.writerow(("shape action order mode seed trace layout_at_5 sha256 source_exit from_cpp "
                         "return_exit counts observables xyz rng").split())
        for key in product((shape,), ("change", "remove"), ("add", "rate"), MODES, SEEDS):
            row = run(root/"-".join(map(str, key)), *key)
            writer.writerow([*key, *row])
            f.flush()
            failed += row[3:] != [0, 1, 0, 1, 1, 1, 1]
    print("C++ differences", failed, "of 64")
    assert not failed


if __name__ == "__main__":
    main(os.environ["BODY_VOLUME"])
