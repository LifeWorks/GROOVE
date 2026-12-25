"""Place the old partners using a fresh coordinate file, then add residents."""
import csv
from hashlib import sha256
from itertools import product
from math import dist, hypot
import shutil

from compartment_add import trace
from compartment_partners import root, rust, fixture, outputs, prepare, compare, invoke, returned


def centers(path):
    lines = (path/"restart.rsdat").read_text().splitlines()
    n = int(lines[1].split()[2])
    return [tuple(map(float, row.split()[2:5])) for row in lines[3:3+n]]


def place(lines, order, pair):
    for kind, center in zip("DC", pair):
        idx = order.index(kind)
        choices = []
        for axis, sign in product(range(3), (-1, 1)):
            position = [round(v+sign*1.008*(axis == i), 3) for i, v in enumerate(center)]
            margin = (24-hypot(*position))*(1 if kind == "D" else -1)
            if margin > 0 and max(map(abs, position)) < 47.95:
                choices.append((margin, position))
        _, selected = max(choices)
        lines[idx] = lines[idx][:30]+"".join(f"{v:8.3f}" for v in selected)
    return "\n".join(lines)+"\n"


def release():
    labels = ("C(z) + T(x) <-> C(z!1).T(x!1)", "D(z) + J(x) <-> D(z!1).J(x!1)")
    return "start reactions\n"+"".join(
        "    "+row+"\n    onRate3Dka = 0\n    offRatekb = 1e9\n" for row in labels)+"end reactions\n"


def products(folder):
    lines = (folder/"restart.rsdat").read_text().splitlines()
    step = int(lines[1].split()[1])
    with (folder/"copy_numbers_time.dat").open() as f:
        counts = list(csv.DictReader(f))[-1]
    result = tuple(int(counts[k]) for k in ("C(z!1).T(x!1)", "D(z!1).J(x!1)"))
    with (folder/"observables_time.dat").open() as f:
        reader = csv.DictReader(f)
        assert reader.fieldnames == ["Time (s)", "CT", "DJ"]
        samples = list(reader)
    if step == 0:
        assert not samples and float(counts["Time (s)"]) == 0
    else:
        assert samples and tuple(int(samples[-1][k]) for k in ("CT", "DJ")) == result
    assert sum(result) == int(lines[1].split()[5])
    return result


def experiment(order, seed, variant, runs, trials):
    key = [order, seed, variant]
    folder = root/"-".join(key)
    assert prepare(folder, order) == order
    for name in ("J.mol", "T.mol", "residents.add"):
        shutil.copy(fixture/name, folder)
    (folder/"split.add").write_text(release())
    edits = ["stop", "residents", "split", "open"]

    def solve(tag, source, length, until, stage=None):
        cmd = [rust, "-f", "model.inp", "--until", str(until), "--export-cpp", "--out", tag]
        for edit in edits[:length]:
            cmd.extend(["-a", edit+".add"])
        if not source:
            cmd.extend(["-c", "coords", "-s", seed])
        elif stage is None:
            cmd.extend(["-r", source+"/restart.rsdat"])
        else:
            cmd.extend(["--import-cpp", source+"/restart.dat", "--cpp-rng", source+"/rng_state",
                        "--cpp-stage", str(stage)])
        rc = invoke(folder, tag, cmd)
        if rc:
            print(key, tag, (folder/(tag+".log")).read_text().splitlines()[-1])
            assert stage is not None, (key, tag)
            return "exit-"+str(rc)
        return "ok"

    solve("original", None, 0, 0)
    solve("probe", "original", 2, 0)
    pair = centers(folder/"probe")[-2:]
    if variant == "contact":
        path = folder/"coords"
        path.write_text(place(path.read_text().splitlines(), order, pair))
    solve("base", None, 0, 0)
    solve("added", "base", 2, 0)
    bodies = centers(folder/"added")
    assert bodies[-2:] == pair and bodies[:4] == centers(folder/"base")
    gaps = [dist(bodies[order.index(k)], p) for k, p in zip("DC", pair)]
    if variant == "contact":
        assert all(1.007 <= d <= 1.009 for d in gaps)
    assert products(folder/"added") == (0, 0)
    solve("joined", "added", 2, 1)
    solve("pause", "joined", 3, 1)
    solve("loose", "pause", 3, 2)
    solve("open", "loose", 4, 2)
    contacts = products(folder/"joined")
    assert products(folder/"pause") == contacts
    assert products(folder/"loose") == products(folder/"open") == (0, 0)
    checks = []
    for src, writer, length, end, target in (
            ("base", 0, 2, 1, "joined"), ("added", 2, 2, 1, "joined"),
            ("joined", 2, 3, 2, "loose"), ("pause", 3, 3, 2, "loose"),
            ("loose", 3, 4, 10, "resumed")):
        if target == "resumed":
            solve(target, "open", 4, 10)
        for prefix, stage in (("n", None), ("s", writer)):
            tag = prefix+src
            status = solve(tag, src, length, end, stage)
            if status == "ok":
                status = compare(folder/tag, folder/target)
                if prefix == "n":
                    assert (folder/tag/"restart.rsdat").read_bytes() == (folder/target/"restart.rsdat").read_bytes()
            checks.append(status)
    solve("held", "joined", 2, 10)
    solve("released", "pause", 3, 10)
    assert products(folder/"held") == contacts and products(folder/"released") == (0, 0)
    for src, dest, cut in (("joined", "held", 1), ("pause", "released", 1), ("open", "resumed", 2)):
        labels = trace(folder/dest, order+"JT", cut, 10)
        assert labels[0] == order+"JT"
        changes = sum(a != b for u, v in zip(labels, labels[1:]) for a, b in zip(u, v))
        if dest != "resumed":
            assert changes == 0
        result = returned(folder, src, dest, cut, seed, True)
        trials.writerow([*key, dest, changes, result,
                         *(sha256((folder/dest/f).read_bytes()).hexdigest() for f in outputs)])
    runs.writerow([*key, *gaps, *contacts, *checks])
    print(*key, *contacts, *checks)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    with (root/"contacts.tsv").open("w") as f, (root/"returns.tsv").open("w") as g:
        runs = csv.writer(f, delimiter="\t", lineterminator="\n")
        trials = csv.writer(g, delimiter="\t", lineterminator="\n")
        keys = ["order", "seed", "variant"]
        runs.writerow(keys+["DJ_nm", "CT_nm", "CT", "DJ"]+[p+t for t in
            ("base", "added", "joined", "pause", "loose") for p in ("n", "s")])
        trials.writerow(keys+"branch changes return copies obs trajectory final rng".split())
        for params in product(("BCDA", "ADCB"), ("1", "2", "7", "17", "123", "832"), ("free", "contact")):
            experiment(*params, runs, trials)
            f.flush()
            g.flush()
