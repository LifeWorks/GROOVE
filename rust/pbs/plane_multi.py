"""Competing and concurrent explicit plane conversions with a common adapter."""
import csv
import itertools
import re

from explicit_rates import root, rust, invoke, run, rows, outputs, stop
from plane_catalysts import setup


def contacts(folder, first, case, label, seed):
    setup(folder, "switch", "123", first, "distinct" if label == "distinct" else "shared")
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


def measure(first, case, label, seed, stream):
    name = "-".join((first, case, label))
    folder = root / f"{name}-{seed}"
    n = contacts(folder, first, case, label, seed)
    info = run(44, name, seed, (folder, 0.))
    counts = rows(folder / "direct", outputs[0])
    observables = rows(folder / "direct", outputs[1])
    assert len(counts) == len(observables) == 11
    previous = 0
    for t, (row, obs) in enumerate(zip(counts[1:], observables[1:]), 1):
        changed = int(row[2])
        assert int(row[1]) + changed + int(row[16]) == n and previous <= changed
        previous = changed
        bonds = int(row[26]) + int(row[27])
        assert bonds in (0, 1)
        values = dict(zip(observables[0], obs))
        a, b = int(values["pip2P"]), int(values.get("otherP", 0))
        assert a + b == changed + (bonds if label == "bond" else 0)
        stream.writerow([first, case, label, seed, stop, t, changed, bonds, a, b])
    return info


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    with (root / "plane_multi.tsv").open("w") as f, (root / "plane_steps.tsv").open("w") as log:
        w = csv.writer(f, delimiter="\t", lineterminator="\n")
        cases = csv.writer(log, delimiter="\t", lineterminator="\n")
        keys = "first case label seed edit "
        w.writerow((keys+"parent middle active cut final native serial incoming return1 return4 counts "
                    "observables xyz last rng centers floor_lift_nm").split())
        cases.writerow((keys+"step converted bonds pip2P otherP").split())
        for params in itertools.product(("syn", "alt"), ("dual", "contest", "adapter"),
                                        ("distinct", "shared", "bond"), ("123", "17", "832")):
            print(*params, stop, flush=True)
            result = measure(*params, cases)
            w.writerow([*params, stop, *result])
            f.flush()
            log.flush()
            print(*result[:10], flush=True)
