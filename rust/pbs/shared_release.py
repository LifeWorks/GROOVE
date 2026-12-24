"""Compare a single state change shared by two rigid release channels (#249)."""
import csv
from itertools import product
from pathlib import Path
import subprocess

from site_switch import cpp, exchange, root, rust

FIXTURE = Path("rust/tests/fixtures/trimers")
TEMPLATES = Path("sample_inputs/VALIDATE_SUITE/hetTrimer")
# (ordinary, catalytic) contributions, in C+A then A+B order, plus the free rate.
RATES = {
    "B": (("1e9", "0"), ("0", "1e9"), "0"),
    "C": (("0", "1e9"), ("1e9", "0"), "0"),
    "mixed": (("8e8", "2e8"), ("3e8", "7e8"), "0"),
    "free": (("8e8", "2e8"), ("3e8", "7e8"), "1e6"),
}


def prepare(d, shape, order, mode, contact):
    d.mkdir()
    for kind in "ABC":
        name = kind + ".mol"
        data = (TEMPLATES / name).read_text()
        if kind == "A":
            data += "\nstate = a1~U~P\nstate = a2~U~P\n"
        (d / name).write_text(data)
    text = (FIXTURE / "shared-cycle.inp").read_text()
    text = text.replace("start parameters", "start parameters\n    RNGwrite = 1")
    text = text.replace("A : 1", "A : 1(a1~U,a2~U)")
    if shape != "box":
        text = text.replace("WaterBox = [321.47, 321.47, 321.47]",
                            "isSphere = true\n    sphereR = 100")
    header, body = text.split("start reactions")
    left, right = body.split("end reactions")[0].split("    A(a1) + B")
    rules = [left, "    A(a1) + B" + right]
    *rates, free = RATES[mode]
    for i, (off, cat) in enumerate(rates):
        fields = (f"offRatekb = {off}\n    kcat = {cat}\n"
                  "    coupledRxnLabel = activate\n    observeLabel = bound")
        rules[i] = (rules[i].replace("A(a1)", "A(a1~U)").replace("A(a1!1)", "A(a1~U!1)")
                    .replace("offRatekb = 1e9", fields))
    rules.insert(order, f"    A(a1~U) -> A(a1~P)\n    rate = {free}\n"
                        "    rxnLabel = activate\n    observeLabel = changed\n")
    (d / "model.inp").write_text(header + "start reactions\n" + "\n".join(rules) + "end reactions\n")
    name = "intrinsic-cycle.txt" if contact == "B" else "shared-both.txt"
    coords = (FIXTURE / name).read_text()
    if shape == "wall":
        # Keep the distant C inside the sphere for the B-only control.
        coords = "".join(line[:30] + f"{float(line[30:38])+94:8.3f}" + line[38:]
                         if contact != "B" or " C " not in line else line
                         for line in coords.splitlines(keepends=True))
    (d / "coords").write_text(coords)


def frames(path):
    with (path / "copy_numbers_time.dat").open() as f:
        header, *rows = csv.reader(f)
    xyz = (path / "trajectory.xyz").read_bytes().splitlines()
    assert len(rows) in (11, 12) and len(xyz) in (121, 132)
    if len(rows) == 12:
        assert rows[-1][1:] == rows[-2][1:]
    return header, rows[:11], [xyz[i+2:i+11] for i in range(0, 121, 11)]


def observations(d, rows, step):
    expected = [["Time (s)", "bound", "changed"]]
    for row in rows[1:]:
        *_, ac, ab = map(int, row[1:])
        expected.append([row[0], str(ac + ab), row[2]])

    def check(folder):
        file = d / folder / "observables_time.dat"
        if not file.is_file():
            return False
        with file.open() as f:
            actual = list(csv.reader(f))
        if folder in ("rs", "DATA"):
            target = expected
        elif folder == "back/DATA":
            target = expected[step+1:]
        else:
            target = expected[:1] + expected[step:]
        return actual == target or actual == target + target[-1:]

    return "".join(str(int(check(f))) for f in ("rs", "DATA", "native", "import", "back/DATA"))


def run(shape, order, mode, contact, seed):
    d = root / f"{shape}-{order}-{mode}-{contact}-{seed}"
    prepare(d, shape, order, mode, contact)
    reference = cpp if shape == "box" else root / "sphere"
    start = ["-c", "coords"]
    opts = ["--serial-neighbors"]
    args = ["-f", "model.inp", "-s", str(seed), *start]
    for name, cmd in (("cpp", [reference, *args]), ("rust", [rust, *args, *opts, "--out", "rs"])):
        with (d / (name + ".log")).open("w") as out:
            subprocess.run(cmd, cwd=d, stdout=out, stderr=out, timeout=45, check=True)
    labels, counts, xyz = frames(d / "DATA")
    header, values, positions = frames(d / "rs")
    trace = ""
    for row in values:
        u, p, other, unused, b1, b2, c1, c2, ac, ab = map(int, row[1:])
        assert u+p+ac+ab == other == b1 == c2 == b2+ab == c1+ac == 1 and unused == 0
        trace += "P" if p else "B" if ab else "C" if ac else "."
    if "P" in trace:
        assert trace[trace.index("P"):] == "P" * trace.count("P")
        if mode in ("B", "C"):
            assert trace[trace.index("P")-1] == mode
    rng = all((d / f"RESTARTS/rng_state{i}").read_bytes()[:4996] ==
              (d / f"rs/RESTARTS/rng_state{i}").read_bytes()[:4996] for i in range(1, 11))
    step = 1 if seed == 123 else 3
    resume = exchange(d, seed, start, opts, reference, step)
    return [step, trace, int(labels == header), int(counts == values), int(xyz == positions),
            int(rng), *resume, observations(d, values, step)]


def main():
    matched = 0
    changed = set()
    with (root / "shared_release.tsv").open("w") as table:
        writer = csv.writer(table, delimiter="\t", lineterminator="\n")
        writer.writerow(("shape order mode contact seed cut trace labels counts xyz rng "
                         "native from_cpp to_cpp counters").split())
        for shape, order, mode, (contact, seed) in product(
                ("box", "sphere", "wall"), range(3), RATES,
                (("both", 123), ("B", 123), ("both", 17), ("both", 832))):
            key = shape, order, mode, contact, seed
            row = run(*key)
            writer.writerow([*key, *row])
            table.flush()
            matched += row[2:] == [1] * 7 + ["11111"]
            if "P" in row[1]:
                changed.add(row[1][row[1].index("P")-1])
    print("Fresh, exchange and counter matches", matched, "changed after", sorted(changed))
    assert matched == 144 and changed == {"B", "C", "."}


if __name__ == "__main__":
    main()
