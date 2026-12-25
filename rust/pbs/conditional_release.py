"""Two competitors share a catalytic switch through disjoint rate conditions."""
import csv
from itertools import product
import os
import re
import subprocess

from shared_release import prepare, frames, observations
from site_switch import cpp, rust, root, exchange


def setup(d, shape, order, reverse, gate, schedule):
    prepare(d, shape, order, "mixed", "both")
    path = d/"model.inp"
    prefix, body = path.read_text().split("start reactions")
    prefix = prefix.replace("a1~U,a2~U", f"a1~U,a2~{gate}")
    body = body.split("end reactions")[0]
    rows = re.split(r"(?m)(?=^[ \t]*[AC]\(.*->)", body)
    assert len(rows) == 4
    full = single = prefix+"start reactions"+rows[0]
    for row in rows[1:]:
        if "<->" not in row:
            full += row
            single += row
            continue
        for state in "UP":
            fast = ("B(" in row) == (state == "U")
            on = "1e7" if fast else "0" if schedule == "select" else "1.5e6"
            branch = row.replace("onRate3Dka = 1e7", "onRate3Dka = "+on)
            if state == gate:
                single += branch
            branch = branch.replace("A(a1~U)", f"A(a1~U,a2~{state})").replace(
                "A(a1~U!1)", f"A(a1~U!1,a2~{state})")
            if reverse and state == "P":
                reaction, rest = branch.split("\n", 1)
                left, right = reaction.strip().split(" <-> ")
                # This fixture has equal endpoint normals and theta and phi angles.
                branch = "    "+" + ".join(reversed(left.split(" + ")))+" <-> "+(
                    ".".join(reversed(right.split("."))))+"\n"+rest
            if state == "P" and os.environ.get("COMPACT_CONDITIONS") == "1":
                # The geometry and observation belong to the first declaration.
                # The release action still needs the label and kcat on each row.
                fields = {"onRate3Dka", "offRatekb", "kcat", "coupledRxnLabel"}
                kept = [line for line in branch.splitlines()
                        if "<->" in line or line.split("=",1)[0].strip() in fields]
                assert len(kept) == 5
                branch = "\n".join(kept)+"\n"
            full += branch
    path.write_text(full+"end reactions\n")
    (d/"projected.inp").write_text(single+"end reactions\n")


def invoke(d, tag, command, strict=True):
    with (d/(tag+".log")).open("w") as log:
        return subprocess.run(command, cwd=d, stdout=log, stderr=log, timeout=45, check=strict).returncode


def run(shape, order, reverse, gate, schedule, seed):
    d = root/f"{shape}-{order}-{reverse}-{gate}-{schedule}-{seed}"
    setup(d, shape, order, reverse, gate, schedule)
    reference = cpp if shape == "box" else root/"sphere"
    args = ["-s", str(seed), "-c", "coords"]
    for name, path in (("rs","model.inp"), ("projection","projected.inp")):
        invoke(d, name, [rust, "-f", path, *args, "--serial-neighbors", "--out", name])
    model = frames(d/"rs")
    assert model == frames(d/"projection")
    assert (d/"rs/observables_time.dat").read_bytes() == (d/"projection/observables_time.dat").read_bytes()
    for i in range(1, 11):
        assert (d/f"rs/RESTARTS/rng_state{i}").read_bytes() == (d/f"projection/RESTARTS/rng_state{i}").read_bytes()
    trace = ""
    for row in model[1]:
        u, p, gu, gp, b1, b2, c1, c2, ac, ab = map(int, row[1:])
        assert u+p+ac+ab == gu+gp == b1 == c2 == b2+ab == c1+ac == 1
        assert gp == int(gate == "P")
        if schedule == "select":
            assert (ac if gate == "U" else ab) == 0
        trace += "P" if p else "B" if ab else "C" if ac else "."
    if "P" in trace:
        assert trace[trace.index("P")-1] in "BC"
        assert trace[trace.index("P"):] == "P"*trace.count("P")
    status = invoke(d, "cpp", [reference, "-f", "model.inp", *args], strict=False)
    checks = ["na"]*4
    if status == 0:
        actual = frames(d/"DATA")
        rng = all((d/f"RESTARTS/rng_state{i}").read_bytes()[:4996] ==
                  (d/f"rs/RESTARTS/rng_state{i}").read_bytes()[:4996] for i in range(1, 11))
        checks = [*(int(x == y) for x, y in zip(actual, model)), int(rng)]
    step = 1 if seed == 123 else 3
    result = exchange(d, seed, ["-c","coords"], ["--serial-neighbors"], reference, step)
    assert result[0] == 1
    invoke(d, "reimport", [rust, "-f", "model.inp", "--serial-neighbors", "--import-cpp",
                           "split/restart.dat", "--cpp-rng", "split/rng_state", "--out", "reimport"])
    for file in ("copy_numbers_time.dat", "observables_time.dat", "final_coords.xyz"):
        assert (d/"native"/file).read_bytes() == (d/"reimport"/file).read_bytes()
    for i in range(step+1, 11):
        assert (d/f"reimport/RESTARTS/rng_state{i}").read_bytes() == (d/f"rs/RESTARTS/rng_state{i}").read_bytes()
    counters = observations(d, model[1], step)
    assert counters[0] == counters[2] == "1"
    return step, trace, status, *checks, *result, counters


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    with (root/"conditional_release.tsv").open("w") as report:
        rows = csv.writer(report, delimiter="\t", lineterminator="\n")
        rows.writerow(("shape order reverse gate schedule seed cut trace cpp labels counts xyz rng "
                       "native from_cpp to_cpp counters").split())
        for key in product(("box","sphere","wall"), range(3), (0,1), "UP", ("select","race"), (123,17)):
            print(*key)
            rows.writerow([*key,*run(*key)])
            report.flush()
