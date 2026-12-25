"""Competing and concurrent explicit plane conversions with a common adapter."""
import csv
import itertools
import os
import re

from explicit_rates import root, rust, invoke, run, rows, outputs, stop
from plane_catalysts import setup


targets = os.environ.get("PLANE_TARGETS", "0") == "1"
plane_first = os.environ.get("PLANE_FIRST", "none")
assert plane_first == "none" or targets and plane_first in ("alt", "both")


def split_targets(folder):
    template = folder / "pip2.mol"
    text = template.read_text()
    assert text.count("head~U~P") == 1
    template.write_text(text.replace("head~U~P", "head~U~P~Q"))
    for name in ("model.inp", "middle", "active"):
        path = folder / name
        text = path.read_text()
        assert text.count("alt(pi) + pip2(head~P)") == text.count("syn(pi) + pip2(head~P)") == 1
        text = text.replace("alt(pi) + pip2(head~P)", "alt(pi) + pip2(head~Q)")
        for catalyst, target in (("syn", "P"), ("alt", "Q")):
            if plane_first in ("both", catalyst):
                before = f"{catalyst}(pi) + pip2(head~U)"
                after = f"{catalyst}(pi) + pip2(head~{target})"
                assert text.count(before) == text.count(after) == 1
                text = text.replace(before, f"pip2(head~U) + {catalyst}(pi)")
                text = text.replace(after, f"pip2(head~{target}) + {catalyst}(pi)")
        path.write_text(text)


def contacts(folder, first, case, label, seed):
    setup(folder, "switch", "123", first, "shared" if label == "bond" else label)
    if targets:
        split_targets(folder)
    path = folder / "model.inp"
    model = path.read_text()
    n = 2 if case == "dual" else 1
    model = model.replace("pip2 : 1", f"pip2 : {n}")
    bond = r"((?:syn|alt)\(ap\) \+ ap2\(sy\) <-> .*\n\s*onRate3Dka\s*=\s*)\S+"
    model, count = re.subn(bond, r"\g<1>1e7", model)
    assert count == 2
    if label == "bond":
        model, count = re.subn(bond, r"\g<1>1e7\n    observeLabel = pip2P", model)
        assert count == 2
    path.write_text(model)
    names = ["pip2"] * n + ["ap2", "clat", first, "alt" if first == "syn" else "syn"]
    floor = -247.
    far = [[i*80.-40., 0., floor] for i in range(n)]
    far += [[80., 0., 0.], [145., 0., 0.], [-100., 0., 0.], [-160., 0., 0.]]

    def write(points):
        with (folder / "coords").open("w") as f:
            for i, (name, p) in enumerate(zip(names, points), 1):
                f.write(f"ATOM  {i:5d} COM  {name:8}{i:<5}" + "".join(f"{x:8.3f}" for x in p) + "\n")

    write(far)
    rc = invoke(folder, "rotations", [rust, "-f", "model.inp", "-s", seed, "-c", "coords",
                                      "--serial-neighbors", "--until", "0", "--out", "rotations"])
    assert rc == 0, (folder, "rotations", rc)
    xyz = [[float(v) for v in line.split()[1:]]
           for line in (folder / "rotations/trajectory.xyz").read_text().splitlines()[2:]]
    starts = [2*i for i in range(n)] + [2*n+i for i in (0, 4, 11, 14)]
    assert [xyz[i] for i in starts] == far

    def position(slot, site, target, gap):
        tip = xyz[starts[slot] + site]
        point = [t + d + x - y for x, y, t, d in zip(far[slot], tip, target, gap)]
        far[slot] = point

    position(n+2, 2, xyz[1], (-0.40 if case == "contest" else 0., 0., 1.005))
    if case == "adapter":
        position(n+3, 1, xyz[starts[n]+3], (1.005, 0., 0.))
    else:
        position(n+3, 2, xyz[1 if case == "contest" else 3],
                 (0.40 if case == "contest" else 0., 0., 1.005))
    write(far)
    return n


def measure(first, case, label, seed, stream, recorded=None):
    name = "-".join((first, case, label))
    folder = root / f"{name}-{seed}"
    n = contacts(folder, first, case, label, seed)
    info = run(44, name, seed, (folder, 0.), recorded=recorded)
    counts = rows(folder / "direct", outputs[0])
    observables = rows(folder / "direct", outputs[1])
    assert len(counts) == len(observables) == 11
    offset = int(targets)
    if targets:
        assert counts[0][1:4] == ["pip2(head~U)", "pip2(head~P)", "pip2(head~Q)"]
    previous = (0, 0)
    for t, (row, obs) in enumerate(zip(counts[1:], observables[1:]), 1):
        p, q = int(row[2]), int(row[3]) if targets else 0
        changed = p + q
        assert int(row[1]) + changed + int(row[16+offset]) == n
        assert previous[0] <= p and previous[1] <= q
        previous = p, q
        bonds = int(row[26+offset]) + int(row[27+offset])
        assert bonds in (0, 1)
        values = dict(zip(observables[0], obs))
        a, b = int(values["pip2P"]), int(values.get("otherP", 0))
        assert a + b == changed + (bonds if label == "bond" else 0) - (q if label == "silent" else 0)
        if targets:
            assert ("otherP" in values) == (label == "distinct")
            if label == "distinct":
                assert (a, b) == (p, q)
        stream.writerow([first, case, label, seed, stop, t, changed, bonds, a, b]
                        + ([p, q] if targets else []))
    return info


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    recorded = None
    if os.environ.get("PLANE_RECORDED") == "1":
        from plane_recorded import replay
        recorded = replay(plane_first, stop)
    with (root / "plane_multi.tsv").open("w") as f, (root / "plane_steps.tsv").open("w") as log:
        w = csv.writer(f, delimiter="\t", lineterminator="\n")
        cases = csv.writer(log, delimiter="\t", lineterminator="\n")
        keys = "first case label seed edit "
        w.writerow((keys+"parent middle active cut final native serial incoming return1 return4 counts "
                    "observables xyz last rng centers floor_lift_nm").split())
        cases.writerow((keys+"step converted bonds pip2P otherP").split() + (["P", "Q"] if targets else []))
        labels = ("distinct", "shared", "bond") + (("silent",) if targets else ())
        for params in itertools.product(("syn", "alt"), ("dual", "contest", "adapter"),
                                        labels, ("123", "17", "832")):
            print(*params, stop, flush=True)
            result = measure(*params, cases, recorded)
            w.writerow([*params, stop, *result])
            f.flush()
            log.flush()
            print(*result[:10], flush=True)
