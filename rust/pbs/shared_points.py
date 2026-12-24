"""Two reversible point products refer to a single state or removal action (#250)."""
import csv
from itertools import product
from pathlib import Path
import subprocess

from site_switch import cpp, exchange, root, rust

FIXTURE = Path("rust/tests/fixtures/coupled")
TEMPLATES = Path("sample_inputs/VALIDATE_SUITE/michaelis_menten")
RATES = {
    "E": (("0", "1e9"), ("1e9", "0"), "0"),
    "F": (("1e9", "0"), ("0", "1e9"), "0"),
    "mixed": (("3e8", "7e8"), ("8e8", "2e8"), "0"),
    "free": (("3e8", "7e8"), ("8e8", "2e8"), "2e5"),
}


def prepare(d, action, shape, order, mode, contact):
    d.mkdir()
    e = (TEMPLATES / "E.mol").read_text()
    s = (TEMPLATES / "S.mol").read_text()
    (d / "E.mol").write_text(e)
    (d / "F.mol").write_text(e.replace("= E", "= F"))
    (d / "S.mol").write_text(s if action == "change" else s.replace("state = ser~U~P", ""))
    text = (FIXTURE / "convert.inp").read_text()
    header = text.split("start reactions")[0].replace("start parameters", "start parameters\n    RNGwrite = 1")
    header = header.replace("E : 1", "E : 1\n    F : 1")
    if shape == "sphere":
        header = header.replace("waterBox = [144.22,144.22,144.22]", "isSphere = true\n    sphereR = 100")
    if action == "remove":
        header = header.replace(" (ser~U)", "")
    src = "S(ser~U)" if action == "change" else "S(ser)"
    target = "S(ser~P)" if action == "change" else "NULL"
    *rates, free = RATES[mode]
    rows = []
    for (left, right), (off, cat) in zip((("E(kin)", src), (src, "F(kin)")), rates):
        bound = left.replace(")", "!1)") + "." + right.replace(")", "!1)")
        rows.append(f"""    {left} + {right} <-> {bound}
    onRate3Dka = 1e8
    offRatekb = {off}
    kcat = {cat}
    sigma = 1
    coupledRxnLabel = convert
    observeLabel = bound
    norm1 = [0,0,1]
    norm2 = [0,0,1]
    assocAngles = [nan,nan,nan,nan,nan]
""")
    rows.insert(order, f"    {src} -> {target}\n    rate = {free}\n"
                       "    rxnLabel = convert\n    observeLabel = changed\n")
    (d / "model.inp").write_text(header + "start reactions\n" + "\n".join(rows) + "end reactions\n")
    lines = (FIXTURE / "convert.txt").read_text().splitlines()
    far = "  30.000  30.000  30.000"
    if contact == "F":
        lines[1] = lines[1][:30] + far
    f = far if contact == "E" else "  -1.503   0.000   0.000"
    lines.append("ATOM      3 COM    F     3    " + f)
    (d / "coords").write_text("\n".join(lines) + "\n")


def frames(path):
    with (path / "copy_numbers_time.dat").open() as f:
        header, *rows = csv.reader(f)
    assert len(rows) in (11, 12)
    if len(rows) == 12:
        assert rows[-1][1:] == rows[-2][1:]
    xyz = (path / "trajectory.xyz").read_bytes().splitlines()
    # The C++ header can include the former S site and center on the
    # retirement step (#7). Use the actual frame boundaries, count each
    # endpoint independently, and report every inconsistent header.
    markers = [i for i, line in enumerate(xyz) if line.startswith(b"iteration:")]
    steps = [int(xyz[i].split()[1]) for i in markers]
    assert steps in [list(range(11)), list(range(11)) + [10]] and markers[0] == 1
    positions, stale = [], []
    for step, pos, stop in zip(steps, markers, markers[1:] + [len(xyz)+1]):
        stated = int(xyz[pos-1])
        points = xyz[pos+1:stop-1]
        *free, es, sf = map(int, rows[step][1:])
        live = sum(free) + 2*(es+sf)
        assert len(points) == 2*live and points[::2] == points[1::2]
        assert sorted(p.split()[0] for p in points[::2]) == sorted([b"E", b"F"] + [b"S"]*(live-2))
        if stated != len(points):
            assert path.name == "DATA" and stated == 6 and live == 2
            stale.append(str(step))
        positions.append(points)
    terminal = "-"
    if len(positions) == 12:
        # #148: a last-step removal can permute the second step-10 frame.
        # Each point's site and center have already been checked above.
        assert sorted(positions[-1][::2]) == sorted(positions[-2][::2])
        terminal = "same" if positions[-1] == positions[-2] else "permuted"
    return header, rows[:11], positions[:11], ",".join(stale) or "-", terminal


def observations(d, rows, cut, action):
    expected = [["Time (s)", "bound", "changed"]]
    trace = ""
    for line in rows:
        u, *state, e, f, es, sf = map(int, line[1:])
        assert e+es == f+sf == 1 and es+sf <= 1
        if action == "change":
            p, = state
            assert u+p+es+sf == 1
            changed = p
        else:
            assert not state
            changed = u+es+sf
            assert changed in (0, 1)
        if trace:
            expected.append([line[0], str(es+sf), str(changed)])
        trace += "E" if es else "F" if sf else "." if u else "X"

    def check(folder):
        file = d / folder / "observables_time.dat"
        if not file.is_file():
            return False
        with file.open() as f:
            actual = list(csv.reader(f))
        if folder in ("rs", "DATA"):
            target = expected
        elif folder == "back/DATA":
            target = expected[cut+1:]
        else:
            target = expected[:1] + expected[cut:]
        return actual == target or actual == target + target[-1:]

    return trace, "".join(str(int(check(f))) for f in ("rs", "DATA", "native", "import", "back/DATA"))


def self_replay(d, args, opts):
    """Check the step just after the first possible catalytic release."""
    def launch(label, params):
        with (d / (label + ".log")).open("w") as log:
            subprocess.run([rust, *opts, *params, "--out", label], cwd=d, check=True,
                           stdout=log, stderr=log, timeout=45)

    launch("two", [*args, "--until", "2", "--export-cpp"])
    launch("native2", ["-f", "model.inp", "-r", "two/restart.rsdat"])
    launch("serial2", ["-f", "model.inp", "--import-cpp", "two/restart.dat",
                       "--cpp-rng", "two/rng_state"])
    payload = (d/"two/restart.rsdat").read_text()
    assert (d/"native2/restart.rsdat").read_bytes() == (d/"rs/restart.rsdat").read_bytes()
    for name in ("trajectory.xyz", "final_coords.xyz", "copy_numbers_time.dat",
                 "observables_time.dat", "rng_state"):
        assert (d/"native2"/name).read_bytes() == (d/"serial2"/name).read_bytes(), (d, name)
    return payload.split()[1]


def run(action, shape, order, mode, contact, seed, available):
    d = root / f"{action}-{shape}-{order}-{mode}-{contact}-{seed}"
    prepare(d, action, shape, order, mode, contact)
    reference = cpp if shape == "box" else root / "sphere"
    start = ["-c", "coords"]
    opts = ["--serial-neighbors"]
    args = ["-f", "model.inp", "-s", str(seed), *start]
    with (d / "rust.log").open("w") as out:
        subprocess.run([rust, *args, *opts, "--out", "rs"], cwd=d, stdout=out, stderr=out,
                       timeout=45, check=True)
    layout = self_replay(d, args, opts)
    header, values, positions, _, _ = frames(d / "rs")
    cut = 1 if seed == 123 else 3
    if not available:
        trace, obs = observations(d, values, cut, action)
        assert obs[0] == "1" and action == "remove" and shape == "sphere"
        return [cut, trace, *(["-"]*7), "1----", "-", "-", "missing", layout]
    with (d / "cpp.log").open("w") as out:
        subprocess.run([reference, *args], cwd=d, stdout=out, stderr=out, timeout=45, check=True)
    labels, counts, xyz, stale, terminal = frames(d / "DATA")
    first = next((i for i, (a,b) in enumerate(zip(xyz, positions)) if a != b), "-")
    rng = all((d / f"RESTARTS/rng_state{i}").read_bytes()[:4996] ==
              (d / f"rs/RESTARTS/rng_state{i}").read_bytes()[:4996] for i in range(1, 11))
    resume = exchange(d, seed, start, opts, reference, cut)
    trace, obs = observations(d, values, cut, action)
    if "X" in trace:
        assert trace.endswith("X" * trace.count("X"))
        if mode in ("E", "F"):
            assert trace[trace.index("X")-1] == mode
    return [cut, trace, int(labels == header), int(counts == values), int(xyz == positions),
            int(rng), *resume, obs, stale, first, terminal, layout]


def main():
    matched = 0
    physical = 0
    actions = set()
    with Path("rust/reports/9hu/terminal.tsv").open() as history:
        known = {tuple(r[:6]): r[7] != "cpp-failed" for r in list(csv.reader(history, delimiter="\t"))[1:]}
    assert len(known) == 192 and sum(known.values()) == 156
    with (root / "shared_points.tsv").open("w") as table:
        writer = csv.writer(table, delimiter="\t", lineterminator="\n")
        writer.writerow(("action shape order mode contact seed cut trace labels counts xyz rng "
                         "native from_cpp to_cpp counters stale_header first_xyz_difference terminal layout_at_2").split())
        for action, shape, order, mode, (contact, seed) in product(
                ("change", "remove"), ("box", "sphere"), range(3), RATES,
                (("E", 123), ("F", 123), ("both", 17), ("both", 832))):
            key = action, shape, order, mode, contact, seed
            row = run(*key, available=known[tuple(map(str, key))])
            writer.writerow([*key, *row])
            table.flush()
            matched += row[2:10] == [1] * 7 + ["11111"] and row[10:12] == ["-", "-"] and row[12] != "permuted"
            physical += row[2:10] == [1] * 7 + ["11111"]
            if "X" in row[1]:
                actions.add((action, row[1][row[1].index("X")-1]))
    print("Strict matches", matched, "of 192, physical and exchange", physical,
          "of 156 available, actions", sorted(actions))
    print("192 additional native and Rust serial round trips at step 2")
    with (root/"gates.tsv").open("w") as out:
        print("gate\tpassed\ttotal\tresult", file=out)
        for gate, total, n in (("strict", 192, matched), ("available", 156, physical),
                               ("native_at_2", 192, 192), ("rust_serial_at_2", 192, 192)):
            print(gate, n, total, "pass" if n == total else "fail", sep="\t", file=out)
    # The independent replay gate requires all available trajectories.
    # The strict gate still records header and missing-reference failures.
    assert physical == 156 and actions == set(product(("change", "remove"), "EF."))


if __name__ == "__main__":
    main()
