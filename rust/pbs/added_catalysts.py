"""Add two conditional rigid products using the current parent catalytic switch."""
import csv
from hashlib import sha256
from itertools import product
import os
import re
import shutil
import subprocess

from shared_release import prepare
from site_switch import cpp, root, rust

edits = ("slow", "D", "E", "release")
late_switch = os.getenv("LATE_SWITCH") == "1"
forward = "A(a2~U) -> A(a2~P)"
reverse = "A(a2~P) -> A(a2~U)"


def setup(d, shape, order, gate, mode, copies, compact):
    prepare(d, shape, order, "B", "both")
    model = (d / "model.inp").read_text().replace("a1~U,a2~U", f"a1~U,a2~{gate}")
    model = re.sub(r"offRatekb = \S+", "offRatekb = 0", model)
    model = re.sub(r"kcat = \S+", "kcat = 1e-8", model)
    if mode != "held":
        model = model.replace("onRate3Dka = 1e7", "onRate3Dka = 1e-10")
        side, radius = {"free": ("24", "15"), "wide": ("84", "44"), "active": ("42", "24")}[mode]
        model = model.replace("321.47", side).replace("sphereR = 100", f"sphereR = {radius}")
    (d / "model.inp").write_text(model)
    pairs = [r.strip() for r in model.splitlines() if "<->" in r and not r.strip().startswith("#")]
    assert len(pairs) == 2
    (d / "slow").write_text("start reactions\nA(a1~U) -> A(a1~P)\nrate = 1e-8\nend reactions\n")
    (d / "release").write_text("start reactions\n" + "".join(
        f"{row}\nkcat = 1e10\n" for row in reversed(pairs)) +
        (f"{reverse}\nrate = 1e10\n" if late_switch else "") + "end reactions\n")
    template = (d / "B.mol").read_text()
    geometry = """    observeLabel = bound
    norm1 = [0, 4.17774579, -6.75973469]
    norm2 = [0, 4.17774579, -6.75973469]
    sigma = 1
    assocAngles = [2.58801829,2.58801829,0,0,0]
    bindRadSameCom = 1.5
    loopCoopFactor = 0
"""
    for kind in "DE":
        (d / (kind+".mol")).write_text(template.replace("Name = B", "Name = "+kind))
        rules = f"start molecules\n{kind} : {copies}\nend molecules\nstart reactions\n"
        for state in "UP":
            a, b = f"A(a1~U,a2~{state})", f"{kind}(b2)"
            sides = [a, b] if state == "U" else [b, a]
            bound = [s.replace("a1~U", "a1~U!1").replace("b2", "b2!1") for s in sides]
            on = "1e7" if (kind == "D") == (state == "U") else "0"
            rules += "    "+" + ".join(sides)+" <-> "+".".join(bound)+"\n"
            rules += f"    onRate3Dka = {on}\n    offRatekb = 0\n    kcat = 1e9\n    coupledRxnLabel = activate\n"
            if not compact or state == "U":
                rules += geometry
        if late_switch:
            action, rate, label = (forward, "1e10", "gate") if kind == "D" else (reverse, "0", "reset")
            rules += f"    {action}\n    rate = {rate}\n    observeLabel = {label}\n"
        (d / kind).write_text(rules+"end reactions\n")


def gate_state(initial, events, prefix=4, later=False):
    """Predict a free second site and each counter from first-site events alone."""
    if not late_switch or prefix < 2:
        return initial, []
    state, up, down = initial, 0, 1
    for step, (old, new) in enumerate(zip(events, events[1:]), 2):
        if old in "BCDE" and new == "P":
            continue
        if state == "U":
            state, up = "P", up + 1
        elif prefix == 4 and (not later or step > 4):
            state, down = "U", down + 1
    return state, [up, down][:prefix-1]


def read(path):
    with path.open() as f:
        return list(csv.reader(f))


def check(folder, gate, copies):
    _, *samples = read(folder / "copy_numbers_time.dat")
    names, *obs = read(folder / "observables_time.dat")
    labels = ["gate", "reset"] if late_switch else []
    assert names == ["Time (s)", "bound", "changed", *labels] and len(samples) == len(obs) == 10
    trace = ""
    for row, measures in zip(samples, obs):
        u, p, gu, gp, b1, b2, c1, c2, d1, d2, e1, e2, ac, ab, ad, ae = map(int, row[1:])
        n = ac+ab+ad+ae
        assert u+p+n == b1 == b2+ab == c1+ac == c2 == gu+gp == 1
        assert d1 == d2+ad == e1 == e2+ae == copies
        trace += next((k for k, v in zip("CBDEP", (ac, ab, ad, ae, p)) if v), ".")
        state, counters = gate_state(gate, trace)
        assert gu == int(state == "U") and (ae if gu else ad) == 0, (trace, state, row)
        assert list(map(int, measures[1:])) == [n, p, *counters] and measures[0] == row[0], (trace, measures)
    if "P" in trace:
        assert trace[trace.index("P"):] == "P" * trace.count("P")
    return trace


def returned(d, tag, ref, seed, cut, step, copies):
    dest = d / tag
    dest.mkdir()
    for name in ("restart.dat", "rng_state"):
        shutil.copyfile(d / cut / name, dest / name)
    with (dest / "cpp.log").open("w") as log:
        status = subprocess.run([ref, "-r", "restart.dat", "-s", seed], cwd=dest, stdout=log,
                                stderr=log, timeout=45).returncode
    if status:
        return f"exit-{status}"
    if not (dest / "DATA/copy_numbers_time.dat").is_file():
        return "missing"
    target = d / "direct"
    width = 2+3*(3+2*copies)
    for key in ("copy_numbers_time.dat", "observables_time.dat"):
        header, *baseline = read(target / key)
        incoming = read(dest / "DATA" / key)
        if key == "copy_numbers_time.dat":
            if not incoming or incoming[0] != header:
                return "header"
            incoming = incoming[1:]
            expected = baseline[step-1:]
        else:
            expected = baseline[step:]
        if incoming not in (expected, expected+expected[-1:]):
            return key
    xyz = (target / "trajectory.xyz").read_bytes().splitlines()
    actual = (dest / "DATA/trajectory.xyz").read_bytes().splitlines()
    positions = lambda rows: [rows[i+2:i+width] for i in range(0, len(rows), width)]
    expected = positions(xyz)[step:]
    if positions(actual) not in (expected, expected+expected[-1:]):
        return "trajectory"
    if (target / "final_coords.xyz").read_bytes() != (dest / "DATA/final_coords.xyz").read_bytes():
        return "final"
    for t in range(step+1, 11):
        path = f"RESTARTS/rng_state{t}"
        if (dest / path).read_bytes()[:4996] != (target / path).read_bytes()[:4996]:
            return f"rng-{t}"
    return "ok"


def run(shape, mode, order, gate, seed, compact):
    name = f"{shape}-{mode}-{order}-{gate}-{seed}"
    d = root / name
    copies = {"held": 2, "active": 24}.get(mode, 12)
    setup(d, shape, order, gate, mode, copies, compact)
    start = ["-f", "model.inp"]
    sources = ["-s", seed, "-c", "coords"]
    ref = cpp if shape == "box" else root / "sphere"

    def invoke(tag, cmd):
        with (d / (tag+".log")).open("w") as log:
            subprocess.run(cmd, cwd=d, stdout=log, stderr=log, check=True, timeout=45)

    def solve(tag, prefix, state, end):
        args = [rust, *start, "--serial-neighbors", *state, "--until", str(end), "--out", tag, "--export-cpp"]
        for update in edits[:prefix]:
            args.extend(("-a", update))
        invoke(tag, args)

    def native(tag):
        return ["-r", tag+"/restart.rsdat"]

    def serial(tag):
        return ["--import-cpp", tag+"/restart.dat", "--cpp-rng", tag+"/rng_state"]

    def equal(tag, exact):
        files = ["copy_numbers_time.dat", "observables_time.dat", "trajectory.xyz",
                 "final_coords.xyz", "rng_state"]
        files.extend(f"RESTARTS/rng_state{t}" for t in range(2, 11))
        if exact:
            files.extend(("restart.rsdat", "transition_matrix_time.dat"))
        for file in files:
            assert (d / tag / file).read_bytes() == (d / "direct" / file).read_bytes(), (name, tag, file)

    # A rejected reference parent must not discard independent native runs.
    with (d / "cpp.log").open("w") as log:
        status = subprocess.run([ref, *start, *sources], cwd=d, stdout=log, stderr=log, timeout=45).returncode
    solve("parent", 0, sources, 1)
    solve("direct", 4, native("parent"), 10)
    trace = check(d / "direct", gate, copies)
    if status:
        incoming = f"exit-{status}"
    elif any(not (d / "RESTARTS" / file).is_file() for file in ("restart1.dat", "rng_state1")):
        incoming = "missing"
    else:
        solve("incoming", 4, ["--import-cpp", "RESTARTS/restart1.dat", "--cpp-rng", "RESTARTS/rng_state1"], 10)
        equal("incoming", False)
        incoming = "ok"
    prior = "parent"
    for i in range(1, 5):
        tag = "p"+str(i)
        solve(tag, i, native(prior), 1)
        solve("n"+str(i), 4, native(tag), 10)
        equal("n"+str(i), True)
        solve("s"+str(i), 4, serial(tag), 10)
        equal("s"+str(i), False)
        prior = tag
    solve("cut", 4, native("p4"), 5)
    solve("tail", 4, native("cut"), 10)
    assert (d / "tail/restart.rsdat").read_bytes() == (d / "direct/restart.rsdat").read_bytes()
    back = [returned(d, mark, ref, seed, cut, t, copies) for mark, cut, t in (
        ("initial", "p4", 1), ("later", "cut", 5))]
    digests = [sha256((d / "direct" / file).read_bytes()).hexdigest() for file in (
        "copy_numbers_time.dat", "observables_time.dat", "trajectory.xyz", "rng_state")]
    return [copies, trace, 5, 4, incoming, *back, *digests]


if __name__ == "__main__":
    compact = os.getenv("COMPACT_CONDITIONS", "0") == "1"
    with (root/"added_catalysts.tsv").open("w") as f:
        w = csv.writer(f, delimiter="\t", lineterminator="\n")
        w.writerow("shape mode order gate seed copies trace native serial from_cpp initial later counts labels xyz rng".split())
        active = os.getenv("ACTIVE_CATALYSTS") == "1"
        modes = ("active",) if active else ("held", "free", "wide")
        seeds = ("123", "17", "7", "83") if active else ("123", "17")
        if late_switch:
            assert not active
            modes, seeds = ("held", "active"), ("123", "17", "7", "83")
        for key in product(("box", "sphere"), modes, range(3), "UP", seeds):
            print(*key, flush=True)
            row = run(*key, compact)
            w.writerow([*key, *row])
            f.flush()
            print(*row[:7], flush=True)
