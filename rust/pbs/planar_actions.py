"""Compare two centered sites during free and catalytic membrane state changes."""
from concurrent.futures import ThreadPoolExecutor
import csv
from hashlib import sha256
from itertools import product
import os
from pathlib import Path
import shutil
import subprocess

root = Path.cwd().parent
fixtures = Path("rust/tests/fixtures/plane")
templates = Path("sample_inputs/VALIDATE_SUITE/bimolecular_reversible/rev_2D")
rust = root/"cargo/debug/nerdss-rs"
cpp = root/"cpp"
rates = {"switch": (0, 1e9, 0), "free": (1e9, 0, 1e9),
         "release": (1e9, 0, 0), "both": (7e8, 3e8, 2e6)}


def prepare(d, flat, order, mode):
    d.mkdir()
    for name in "AR":
        text = (templates/(name+".mol")).read_text()
        if name not in flat:
            text = text.replace("isLipid = true", "isLipid = false").replace("2.0,2.0,0.0", "2.0,2.0,2.0")
        if name == "A":
            text += "\nstate = a~U~P\n"
        (d/(name+".mol")).write_text(text)
    before, body = (fixtures/"contact.inp").read_text().split("start reactions")
    before = before.replace("A : 1", "A : 1(a~U)").replace("start parameters", "start parameters\n    RNGwrite = 1")
    off, cat, independent = rates[mode]
    pair = body.split("end reactions")[0].strip().replace("A(a", "A(a~U")
    pair = pair.replace("offRatekb = 500.0", f"offRatekb = {off:.0f}\n    kcat = {cat:.0f}\n"
                        "    coupledRxnLabel = convert\n    observeLabel = bond")
    change = f"A(a~U) -> A(a~P)\n    rate = {independent:.0f}\n    rxnLabel = convert\n    observeLabel = changed"
    rows = [pair, change] if order == "after" else [change, pair]
    (d/"model.inp").write_text(before+"start reactions\n    "+"\n    ".join(rows)+"\nend reactions\n")
    shutil.copy(fixtures/"contact.txt", d/"coords")


def rows(folder, name):
    with (folder/name).open() as f:
        return list(csv.reader(f))


def validate(d, flat):
    counts = rows(d, "copy_numbers_time.dat")
    labels = rows(d, "observables_time.dat")
    assert len(counts) == 12 and labels[0] == ["Time (s)", "bond", "changed"]
    trace = ""
    expected = []
    xyz = (d/"trajectory.xyz").read_text().splitlines()
    assert len(xyz) == 66
    for t, (stamp, *values) in enumerate(counts[1:]):
        u, p, r, bond = map(int, values)
        assert u+p+bond == r+bond == 1 and min(u, p, r, bond) >= 0
        trace += "B" if bond else "P" if p else "."
        if t:
            expected.append([stamp, str(bond), str(p)])
        for row in xyz[6*t+2:6*t+6]:
            name, *position = row.split()
            if name in flat:
                assert float(position[-1]) == -5
    assert labels[1:] == expected, (labels, expected)
    if "P" in trace:
        assert trace.endswith("P"*trace.count("P"))
    return trace


def equal(d, a, b):
    return all((d/a/file).read_bytes() == (d/b/file).read_bytes() for file in (
        "trajectory.xyz", "final_coords.xyz", "copy_numbers_time.dat", "observables_time.dat", "rng_state"))


def run(key):
    flat, order, mode, seed = key
    d = root / "-".join(map(str, key))
    prepare(d, flat, order, mode)
    args = ["-f", "model.inp", "-s", str(seed), "-c", "coords"]
    cut = 1 if seed == 123 else 3

    def invoke(where, label, cmd, timeout=90):
        with (where/(label+".log")).open("w") as f:
            try:
                return subprocess.run(cmd, cwd=where, stdout=f, stderr=f, timeout=timeout).returncode
            except subprocess.TimeoutExpired:
                return 124

    def launch(label, params):
        return invoke(d, label, [rust, "--serial-neighbors", *params, "--out", label])

    assert launch("full", args) == 0
    trace = validate(d/"full", flat)
    assert launch("cut", [*args, "--until", str(cut), "--export-cpp"]) == 0
    assert launch("tail", ["-f", "model.inp", "-r", "cut/restart.rsdat"]) == 0
    assert launch("read", ["-f", "model.inp", "--import-cpp", "cut/restart.dat", "--cpp-rng", "cut/rng_state"]) == 0
    native = (d/"full/restart.rsdat").read_bytes()
    assert (d/"tail/restart.rsdat").read_bytes() == native
    assert equal(d, "tail", "read"), d
    reply = [cut, trace, sha256(native).hexdigest()]
    status = invoke(d, "stock", [cpp, *args], 360)

    def files(folder, prefix, start):
        exp = rows(d/"full", "copy_numbers_time.dat")
        real = rows(folder, "copy_numbers_time.dat")
        obs = rows(folder, "observables_time.dat")
        expected = rows(d/"full", "observables_time.dat")
        first = start or 0
        def check(actual, target):
            return int(actual == target or actual == target + [target[-1]])
        rng = all((prefix/f"RESTARTS/rng_state{i}").read_bytes()[:4996] ==
                  (d/f"full/RESTARTS/rng_state{i}").read_bytes()[:4996] for i in range(first+1, 11))
        xyz = (folder/"final_coords.xyz").read_bytes() == (d/"full/final_coords.xyz").read_bytes()
        return [check(real, exp[:1]+exp[first+1:]), check(obs, expected if start is None else expected[start+1:]),
                int(xyz), int(rng)]

    front = ["-"]*6
    if status == 0:
        xyz = (d/"DATA/trajectory.xyz").read_bytes().splitlines()
        expected = (d/"full/trajectory.xyz").read_bytes().splitlines()
        assert len(xyz) in (66, 72)
        scheduled = int(all(xyz[6*t+2:6*t+6] == expected[6*t+2:6*t+6] for t in range(11)))
        imported = launch("from_cpp", ["-f", "model.inp", "--import-cpp", f"RESTARTS/restart{cut}.dat",
                                       "--cpp-rng", f"RESTARTS/rng_state{cut}"])
        front = [*files(d/"DATA", d, None), scheduled, int(imported == 0 and equal(d, "tail", "from_cpp"))]
    back = d/"back"
    back.mkdir()
    for name in ("restart.dat", "rng_state"):
        shutil.copy(d/"cut"/name, back)
    returned = invoke(back, "cpp", [cpp, "-r", "restart.dat", "-s", str(seed)], 360)
    rear = files(back/"DATA", back, cut) if returned == 0 else ["-"]*4
    return [*key, *reply, status, *front, returned, *rear]


if __name__ == "__main__":
    assert __debug__ and os.environ["PLANE_SET"] in ("mixed", "flat")
    layouts = ("AR",) if os.environ["PLANE_SET"] == "flat" else ("A", "R")
    cases = product(layouts, ("before", "after"), rates, (123, 1))
    with (root/"planar_actions.tsv").open("w") as f, ThreadPoolExecutor(max_workers=4) as pool:
        writer = csv.writer(f, delimiter="\t", lineterminator="\n")
        writer.writerow(("planar order mode seed cut trace restart_sha256 cpp_exit counts obs final rng "
                         "xyz from_cpp return_exit back_counts back_obs back_xyz back_rng").split())
        failed = 0
        for row in pool.map(run, cases):
            writer.writerow(row)
            print(*row[:6], *row[7:], flush=True)
            f.flush()
            failed += row[7:] != [0] + [1]*6 + [0] + [1]*4
        assert not failed, failed
