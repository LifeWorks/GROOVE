"""Three rigid bodies with two partners for A's stateful first site."""
import csv
from itertools import product
from pathlib import Path
import subprocess
from site_switch import cpp, rust, root, exchange

fixture = Path("rust/tests/fixtures/trimers")
templates = Path("sample_inputs/VALIDATE_SUITE/hetTrimer")


def run(shape, gate, mode, seed):
    d = root / f"{shape}-{gate}-{mode}-{seed}"
    d.mkdir()
    for kind in "ABC":
        name = kind + ".mol"
        data = (templates / name).read_text()
        if kind == "A":
            data += "\nstate = a1~U~P\nstate = a2~U~P\n"
        (d / name).write_text(data)
    text = (fixture / "shared-cycle.inp").read_text()
    text = text.replace("start parameters", "start parameters\n    RNGwrite = 1")
    text = text.replace("A : 1", "A : 1(a1~U,a2~U)")
    if shape != "box":
        text = text.replace("WaterBox = [321.47, 321.47, 321.47]", "isSphere = true\n    sphereR = 100")
    if mode == "held":
        text = text.replace("offRatekb = 1e9", "offRatekb = 0")
    first, second = text.split("    A(a1) + B")
    def specify(block, label):
        return block.replace("A(a1)", f"A(a1~{label})").replace("A(a1!1)", f"A(a1~{label}!1)")
    text = specify(first, gate[0]) + specify("    A(a1) + B" + second, gate[1])
    (d / "model.inp").write_text(text)
    coords = (fixture / "shared-both.txt").read_text()
    if shape == "wall":
        coords = "".join(line[:30] + f"{float(line[30:38])+94:8.3f}" + line[38:]
                         for line in coords.splitlines(keepends=True))
    (d / "coords").write_text(coords)
    start = ["-c", "coords"]
    opts = ["--serial-neighbors"]
    args = ["-f", "model.inp", "-s", str(seed), *start]
    reference = cpp if shape == "box" else root / "sphere"
    for name, cmd in (("cpp", [reference, *args]), ("rust", [rust, *args, *opts, "--out", "rs"])):
        with (d / (name + ".log")).open("w") as out:
            if subprocess.run(cmd, cwd=d, stdout=out, stderr=out, timeout=45).returncode:
                return [name + "-failed"] + ["-"] * 8

    def frames(path):
        with (path / "copy_numbers_time.dat").open() as f:
            labels, *rows = csv.reader(f)
        xyz = (path / "trajectory.xyz").read_bytes().splitlines()
        assert len(rows) in (11, 12) and len(xyz) >= 121
        return labels, [r[1:] for r in rows[:11]], [xyz[i+2:i+11] for i in range(0,121,11)]

    labels, counts, xyz = frames(d / "DATA")
    header, values, positions = frames(d / "rs")
    def first_difference(a, b):
        return next((i for i, (x,y) in enumerate(zip(a,b)) if x != y), "-")
    rng = next((i for i in range(1,11) if (d/f"RESTARTS/rng_state{i}").read_bytes()[:4996] !=
                (d/f"rs/RESTARTS/rng_state{i}").read_bytes()[:4996]), "-")
    trace = "".join({("0","0"): ".", ("1","0"): "C", ("0","1"): "B"}[tuple(v[-2:])] for v in values)
    return ["ok", int(labels == header), first_difference(counts, values), first_difference(xyz, positions),
            rng, *exchange(d, seed, start, opts, reference), trace]


with (root / "state_competition.tsv").open("w") as table:
    writer = csv.writer(table, delimiter="\t", lineterminator="\n")
    writer.writerow("shape gate mode seed run labels counts xyz rng native from_cpp to_cpp partners".split())
    passed = 0
    for key in product(("box", "sphere", "wall"), ("UU", "UP", "PU", "PP"), ("held", "cycle"), (17, 123)):
        row = run(*key)
        print(*key, *row)
        writer.writerow([*key, *row])
        table.flush()
        passed += row[:8] == ["ok", 1, "-", "-", "-", 1, 1, 1]
    assert passed == 48, passed
