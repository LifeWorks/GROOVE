"""Compare batch grouping, native and serial rod continuations."""
import csv
from hashlib import sha256
from itertools import product
import os
import shutil

from site_switch import cpp, root, rust
from surface_sequence import prepare, run, counts
from surface_exchange import compare

SHAPE = os.environ["BATCH_SHAPE"]
FINISH = os.environ.get("BATCH_FINISH") == "1"
BATCHES = ("BCD", "BC-D", "B-CD", "B-C-D")


def merge(work, group):
    blocks = ["start parameters\n    nItr = 11\nend parameters"]
    for section in ("molecules", "reactions"):
        start, end = "start "+section, "end "+section
        bodies = [(work/(letter+".inp")).read_text().split(start)[1].split(end)[0]
                  for letter in group]
        blocks.append(start+"".join(bodies)+end)
    (work/("add-"+group+".inp")).write_text("\n\n".join(blocks)+"\n")


def base(case, copies, seed):
    work = root/f"{SHAPE}-{case}-{copies}-{seed}"
    sites = prepare(work, SHAPE, case, copies)
    for group in sorted({x for batch in BATCHES for x in batch.split("-")}):
        merge(work, group)
    start = ["-f", "model.inp", "-s", str(seed)]
    if case == "held":
        start.extend(["-c", "start.txt"])
    reader = cpp if SHAPE == "box" else root/"sphere"
    run(work, "original", [reader, *start])
    run(work, "parent", [rust, *start, "--until", "3", "--out", "parent"])
    return work, sites


def digest(path, state=False):
    data = path.read_bytes()
    if state:
        # Exclude only the checksum and the model identity. Retain version.
        header, rest = data.split(b"\n", 1)
        data = header.rsplit(b" ", 1)[0] + b"\n" + rest.split(b" ", 1)[1]
    return sha256(data).hexdigest()


def check(work, seed, sites, copies, batch, mode):
    tag = batch+"-"+mode+"-"
    groups = batch.split("-")

    def solve(label, source, end=10, n=len(groups), phase="active"):
        args = [rust, "-f", "model.inp", "--serial-neighbors", "--until", str(end),
                "--out", tag+label, "--export-cpp"]
        for group in groups[:n]:
            args.extend(["-a", "add-"+group+".inp"])
        if mode != "advance" and phase != "plain":
            args.append("--serial-add" if mode == "reuse" else "--serial-add-current")
            if phase == "finish":
                args.append("--finish-serial-add")
        run(work, tag+label, args+source)
        return work/(tag+label)

    def native(folder):
        return ["-r", folder/"restart.rsdat"]

    def serial(folder):
        return ["--import-cpp", folder/"restart.dat", "--cpp-rng", folder/"rng_state"]

    reloads = []

    def returned(folder, step):
        want = control
        if FINISH and mode != "advance":
            prefix = "finish"+str(step)
            want = solve(prefix, native(folder), phase="finish")
            serial_copy = solve(prefix+"-serial", serial(folder), phase="finish")
            assert compare(want, serial_copy, step, sites, copies) == "ok"
            middle = solve(prefix+"-cut", native(folder), step+2, phase="finish")
            later = solve(prefix+"-plain", native(middle), phase="plain")
            assert (want/"restart.rsdat").read_bytes() == (later/"restart.rsdat").read_bytes()
            reloads.append(digest(want/"restart.rsdat"))
        dest = work/(tag+"back"+str(step))
        dest.mkdir()
        for name in ("restart.dat", "rng_state"):
            shutil.copy(folder/name, dest)
        run(dest, "return", [cpp, "-r", "restart.dat", "-s", str(seed)])
        return compare(want, dest, step, sites, copies, True)

    control = solve("control", native(work/"parent"))
    _, values = counts(control, sites, copies)
    assert len(values) == 8
    final = control/"restart.rsdat"
    original = ["--import-cpp", "RESTARTS/restart3.dat", "--cpp-rng", "RESTARTS/rng_state3"]
    imported = solve("original", original)
    parent = compare(control, imported, 3, sites, copies)
    serial_checks = []
    native_checks = []
    previous = work/"parent"
    for i in range(1, len(groups)+1):
        previous = solve("prefix"+str(i), native(previous), 3, i)
        tag_line = (previous/"restart.dat").read_text().split(" SA1 ")[1].splitlines()[0]
        assert tag_line.split()[1] == "3"
        resumed = solve("split"+str(i), native(previous))
        native_checks.append(final.read_bytes() == (resumed/"restart.rsdat").read_bytes())
        imported = solve("import"+str(i), serial(previous))
        serial_checks.append(compare(control, imported, 3, sites, copies))
    cut = solve("cut", native(previous), 6)
    resumed = solve("tail", native(cut))
    native_checks.append(final.read_bytes() == (resumed/"restart.rsdat").read_bytes())
    imported = solve("middle", serial(cut))
    serial_checks.append(compare(control, imported, 6, sites, copies))
    early, late = returned(previous, 3), returned(cut, 6)
    return [batch, mode, sites-values[0][0], sites-values[-1][0], sum(native_checks),
            serial_checks.count("ok"), parent, early, late,
            digest(previous/"restart.rsdat", True), digest(final, True), digest(final),
            ",".join(serial_checks)] + ((reloads or ["-", "-"]) if FINISH else [])


def main():
    if not __debug__ or SHAPE not in ("box", "sphere"):
        raise SystemExit("select a geometry and keep assertions enabled")
    failures = []
    with (root/"surface_batches.tsv").open("w") as f:
        writer = csv.writer(f, delimiter="\t", lineterminator="\n")
        writer.writerow(("shape case copies seed batch mode initial bound native imports parent early late "
                         "placement state file status").split() + (["plain3", "plain6"] if FINISH else []))
        for (case, copies), seed in product((("held", 1), ("single", 1), ("free", 8)),
                                             (123, 17, 1, 832)):
            work, sites = base(case, copies, seed)
            modes = ("advance", "reuse", "current") if FINISH else ("advance", "reuse")
            for batch, mode in product(BATCHES, modes):
                key = [SHAPE, case, copies, seed]
                row = check(work, seed, sites, copies, batch, mode)
                writer.writerow(key+row)
                f.flush()
                print(*key, *row[:9])
                if row[4:9] != [batch.count("-")+2]*2 + ["ok"]*3:
                    failures.append((key, row[:9], row[12]))
    assert not failures, failures


if __name__ == "__main__":
    main()
