"""Independent return to an eligible point state with two competing partners."""
import csv
from itertools import product
from pathlib import Path
import subprocess

from shared_points import prepare, frames
from site_switch import cpp, rust, root, exchange


def build(folder, shape, mode, order, contact):
    prepare(folder, "change", shape, 1, "free", contact)
    file = folder / "model.inp"
    header, rest = file.read_text().split("start reactions\n")
    e, change, f = rest.split("end reactions")[0].strip().split("\n\n")
    back = "S(ser~P) -> S(ser~U)\n    rate = 5e5\n    observeLabel = returned"
    if mode != "coupled":
        def separate(binding):
            return "\n".join(line for line in binding.splitlines()
                             if "kcat" not in line and "coupledRxnLabel" not in line)
        e, f = separate(e), separate(f)
        if mode == "unlabeled":
            change = change.replace("    rxnLabel = convert\n", "")
        else:
            back += "\n    rxnLabel = restore"
    rules = {"E": e, "F": f, "C": change, "R": back}
    file.write_text(header + "start reactions\n" + "\n\n".join(rules[k] for k in order)
                    + "\nend reactions\n")


def counters(folder, header, rows, cut):
    products = ["E(kin!1).S(ser~U!1)", "S(ser~U!1).F(kin!1)"]
    assert set(header[-2:]) == set(products)
    a, b = [header.index(name) for name in products]
    trace = ""
    expected = [["Time (s)", "bound", "changed", "returned"]]
    changed, restored = 0, 1
    for i, row in enumerate(rows):
        u, p, e, f = map(int, row[1:5])
        es, sf = int(row[a]), int(row[b])
        assert u+p+es+sf == e+es == f+sf == 1
        if i:
            changed += p == 1 and trace[-1] != "P"
            restored += p == 0 and trace[-1] == "P"
            expected.append([row[0], str(es+sf), str(changed), str(restored)])
        trace += "P" if p else "E" if es else "F" if sf else "."
    flags = ""
    for part in ("rs", "DATA", "native", "import", "back/DATA"):
        path = folder / part / "observables_time.dat"
        if not path.exists():
            flags += "-"
            continue
        with path.open() as stream:
            actual = list(csv.reader(stream))
        if part in ("rs", "DATA"):
            target = expected
        elif part == "back/DATA":
            target = expected[cut+1:]
        else:
            target = expected[:1] + expected[cut:]
        flags += str(int(actual == target or actual == target + target[-1:]))
    return trace, flags


def run(shape, mode, order, contact, seed):
    folder = root / f"{shape}-{mode}-{order}-{contact}-{seed}"
    build(folder, shape, mode, order, contact)
    reference = cpp if shape == "box" else root / "sphere"
    args = ["-f", "model.inp", "-s", str(seed), "-c", "coords"]
    options = ["--serial-neighbors"]
    for name, command in [("rust", [rust, *args, *options, "--out", "rs"]), ("cpp", [reference, *args])]:
        with (folder / (name + ".log")).open("w") as log:
            result = subprocess.run(command, cwd=folder, stdout=log, stderr=log, timeout=45)
        if result.returncode:
            return [name+"-failed"] + ["-"]*9
    labels, counts, xyz, stale, _ = frames(folder / "DATA")
    header, values, positions, _, _ = frames(folder / "rs")
    assert stale == "-"
    rng = all((folder / f"RESTARTS/rng_state{i}").read_bytes()[:4996] ==
              (folder / f"rs/RESTARTS/rng_state{i}").read_bytes()[:4996] for i in range(1, 11))
    cut = 1 if seed in (1, 123) else 3
    checks = exchange(folder, seed, ["-c", "coords"], options, reference, cut)
    trace, flags = counters(folder, header, values, cut)
    return [cut, trace, int(labels == header), int(counts == values), int(xyz == positions),
            int(rng), *checks, flags]


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    matched = tested = 0
    with (root/"returns.tsv").open("w") as stream:
        out = csv.writer(stream, delimiter="\t", lineterminator="\n")
        out.writerow("shape mode order contact seed cut trace labels counts xyz rng native imported returned observables".split())
        for key in product(("box", "sphere"), ("coupled", "labeled", "unlabeled"),
                           ("ECFR", "RECF", "CFRE"), ("E", "F", "both"), (1, 17, 123, 832)):
            result = run(*key)
            out.writerow([*key, *result])
            stream.flush()
            tested += 1
            matched += result[2:] == [1]*7 + ["11111"]
            if tested % 24 == 0:
                print(matched, "matched of", tested)
    if matched != 216:
        raise SystemExit("retain all differences in returns.tsv")
