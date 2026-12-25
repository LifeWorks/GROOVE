"""Two successive explicit planar conversions with a checkpoint between them."""
import csv
from itertools import product
from math import ceil

from explicit_rates import align, compare, invoke, outputs, root, rows, run, rust, stop
from plane_catalysts import setup
from plane_multi import split_targets


def setup_cascade(folder, first, label, seed):
    setup(folder, "switch", "123", first, label)
    split_targets(folder)
    catalyst, source = ("alt", "P") if first == "syn" else ("syn", "Q")
    for name in ("model.inp", "middle", "active"):
        path = folder / name
        text = path.read_text()
        pair = catalyst+"(pi) + pip2(head~"
        assert text.count(pair+"U)") == 1
        path.write_text(text.replace(pair+"U)", pair+source+")"))
    if seed != "123":
        align(folder, 19, "switch", seed)


def prepare_cascade(folder, first, label, seed, gap):
    setup_cascade(folder, first, label, seed)
    cmd = [rust, "-f", "model.inp", "-s", seed, "-c", "coords",
           "--serial-neighbors", "--until", "1", "--out", "probe"]
    assert invoke(folder, "probe", cmd) == 0
    points = [[float(x) for x in line.split()[1:]]
              for line in (folder/"probe/final_coords.xyz").read_text().splitlines()[2:]]
    assert len(points) == 19
    path = folder/"coords"
    lines = path.read_text().splitlines()
    start = [float(lines[-1][k:k+8]) for k in (30, 38, 46)]
    shift = [p-q for p, q in zip(points[1], points[-1])]
    shift[2] += float(gap)
    pose = [[float(x) for x in line.split()[1:]]
            for line in (folder/"probe/trajectory.xyz").read_text().splitlines()[2:21]]
    assert pose[16] == start
    bottom = min(p[2] for p in pose[16:])
    lift = max(0, ceil((pose[0][2] + 0.001 - bottom - shift[2])*1000)) / 1000
    shift[2] += lift
    lines[-1] = lines[-1][:30] + "".join(f"{p+d:8.3f}" for p, d in zip(start, shift))
    path.write_text("\n".join(lines)+"\n")
    return lift


def second_import(folder):
    if not (folder/"RESTARTS/restart2.dat").exists():
        return "unavailable"
    cmd = [rust, "-f", "model.inp", "-a", "middle", "-a", "active", "--serial-neighbors"]
    assert invoke(folder, "at2", cmd + ["-r", "parent/restart.rsdat", "--until", "2", "--out", "at2"]) == 0
    assert invoke(folder, "after2", cmd + ["-r", "at2/restart.rsdat", "--until", "10", "--out", "after2"]) == 0
    assert (folder/"after2/restart.rsdat").read_bytes() == (folder/"direct/restart.rsdat").read_bytes()
    rc = invoke(folder, "cpp2", cmd + ["--import-cpp", "RESTARTS/restart2.dat", "--cpp-rng",
                                       "RESTARTS/rng_state2", "--until", "10", "--out", "cpp2"])
    return "import" if rc else compare(folder/"after2", folder/"cpp2")


def measure(first, label, seed, gap, steps):
    name = "-".join((first, label, gap))
    folder = root / f"{name}-{seed}"
    lift = prepare_cascade(folder, first, label, seed, gap)
    history = run(44, name, seed, (folder, lift))
    ref = second_import(folder) if not history[7].startswith("exit-") else "unavailable"
    previous = record_steps(folder, first, label, seed, gap, steps)
    return [*history, ref, previous]


def record_steps(folder, first, label, seed, gap, steps):
    copies, observed = [rows(folder/"direct", file) for file in outputs[:2]]
    assert len(copies) == len(observed) == 11
    assert copies[0][1:4] == ["pip2(head~U)", "pip2(head~P)", "pip2(head~Q)"]
    previous = 0
    for t, (row, obs) in enumerate(zip(copies[1:], observed[1:]), 1):
        u, p, q = map(int, row[1:4])
        assert u == 0 and p+q == 1 and min(p, q) == 0
        done = q if first == "syn" else p
        assert previous <= done and (t > 1 or done == 0)
        previous = done
        syn, alt = (1, done) if first == "syn" else (done, 1)
        values = dict(zip(observed[0], obs))
        a, b = int(values["pip2P"]), int(values.get("otherP", 0))
        assert a == syn + alt * (label == "shared") and b == alt * (label == "distinct")
        steps.writerow([first, label, seed, gap, stop, t, p, q, done, a, b])
    return previous


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    with (root/"cascade.tsv").open("w") as f, (root/"cascade_steps.tsv").open("w") as g:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        steps = csv.writer(g, delimiter="\t", lineterminator="\n")
        key = "first label seed gap edit "
        out.writerow((key+"parent middle active cut final native serial incoming return1 return4 counts "
                      "observables xyz last rng centers floor_lift_nm incoming2 second").split())
        steps.writerow((key+"step P Q second pip2P otherP").split())
        for params in product(("syn", "alt"), ("distinct", "shared", "silent"),
                              ("123", "17", "832"), ("1.005", "1.5")):
            print(*params, stop, flush=True)
            record = measure(*params, steps)
            out.writerow([*params, stop, *record])
            f.flush()
            g.flush()
            print(*record[:10], *record[-2:], flush=True)
