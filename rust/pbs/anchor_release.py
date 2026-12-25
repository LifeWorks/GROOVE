"""Independent edits after a soluble adapter binds the conversion product."""
import csv
from hashlib import sha256
from itertools import product
import os

from explicit_rates import (root, rust, cpp, invoke, rows, compare, returned, outputs,
                            native_outputs, stop)
from state_anchors import BOND, setup, TARGETS

EDITS = ("release_u", "freeze_p", "release_p")
SPLITS = ("held", "u", "moved", "freeze", "open", "cut")


def prepare(folder, order, target, seed="123"):
    setup(folder, order, seed, target)
    text = (folder/"model.inp").read_text().splitlines()
    for name, state, rate in zip(EDITS, "UPP", ("1e9", "0", "1e9")):
        rule, = [row.strip() for row in text if BOND.format(state) in row and "<->" in row]
        (folder/name).write_text(f"start reactions\n{rule}\nonRate3Dka = 0\noffRatekb = {rate}\nend reactions\n")


def state(folder, lo, hi, key, out, first):
    copies, labels = (rows(folder, k) for k in outputs[:2])
    assert len(copies) == len(labels) == hi-lo+2
    for step, (cs, ls) in enumerate(zip(copies[1:], labels[1:]), lo):
        c, v = dict(zip(copies[0], cs)), dict(zip(labels[0], ls))
        values = [int(c[k]) for k in ("pip2(head~U)", "pip2(head~P)", BOND.format("U"), BOND.format("P"))]
        observed = [int(v[k]) for k in ("attachU", "attachP", "pip2P")]
        if step >= first:
            out.writerow([*key, step, *values, *observed])
        engaged = int(step < int(key[-1])+2 and (key[0] == "1" or key[3] == "832"))
        assert values == [0, 1-engaged, 0, engaged] and observed == [0, engaged, 1], (key, step, values, observed)


def measure(key, track):
    speed, order, target, seed, begin = key
    os.environ["ANCHOR_DIFFUSION"] = speed
    folder = root/"-".join(map(str, key))
    prepare(folder, order, target, seed)
    model = ["-f", "model.inp"]
    start = ["-s", seed, "-c", "coords"]
    moved, released = begin+1, begin+2

    def solve(tag, source, count, end, writer=None):
        cmd = [rust, *model, "--serial-neighbors", "--export-cpp", "--until", str(end), "--out", tag]
        for edit in EDITS[:count]:
            cmd += ["-a", edit]
        if source is None:
            cmd += start
        elif writer is None:
            cmd += ["-r", source+"/restart.rsdat"]
        else:
            files = ((f"RESTARTS/restart{begin}.dat", f"RESTARTS/rng_state{begin}") if source == "cpp" else
                     (source+"/restart.dat", source+"/rng_state"))
            cmd += ["--import-cpp", files[0], "--cpp-rng", files[1], "--cpp-stage", str(writer)]
        rc = invoke(folder, tag, cmd)
        if rc:
            print(tag, (folder/(tag+".log")).read_text().splitlines()[-1], flush=True)
            assert writer is not None, (key, tag)
        return "exit-"+str(rc) if rc else "ok"

    solve("held", None, 0, begin)
    solve("u", "held", 1, begin)
    solve("moved", "held", 1, moved)
    solve("freeze", "moved", 2, moved)
    solve("open", "freeze", 3, moved)
    solve("direct", "moved", 3, 10)
    solve("cut", "open", 3, released)
    solve("tail", "cut", 3, 10)
    direct = folder/"direct"
    state(folder/"moved", begin, moved, key, track, begin)
    state(direct, moved, 10, key, track, released)
    final = compare(direct, folder/"tail", ("restart.rsdat", "rng_state", "final_coords.xyz"))
    results = []
    for source, writer, dest, count, end in zip(SPLITS, (0, 1, 1, 2, 3, 3),
            ("moved", "moved", "direct", "direct", "direct", "tail"),
            (1, 1, 3, 3, 3, 3), (moved, moved, 10, 10, 10, 10)):
        for prefix, stage, files in (("n", None, native_outputs), ("s", writer, outputs)):
            tag = prefix+source
            status = solve(tag, source, count, end, stage)
            results.append(status if status != "ok" else compare(folder/dest, folder/tag, files))
    rc = invoke(folder, "cpp", [cpp, *model, *start])
    original = "stock-"+str(rc) if rc else solve("stock", "cpp", 1, moved, 0)
    continuation = "skipped"
    if original == "ok":
        original = compare(folder/"moved", folder/"stock")
        solve("later", "stock", 3, 10)
        continuation = compare(direct, folder/"later")
    back = [returned(folder, tag, step, seed, begin=moved) if step < 10 else "terminal"
            for tag, step in (("open", moved), ("cut", released))]
    return [final, *results, original, continuation, *back,
            *(sha256((direct/k).read_bytes()).hexdigest() for k in outputs),
            sha256((folder/"coords").read_bytes()).hexdigest()]


if __name__ == "__main__":
    if not __debug__ or stop != "stop":
        raise SystemExit("require assertions and the stop schedule")
    with (root/"release.tsv").open("w") as f, (root/"release_events.tsv").open("w") as g:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        track = csv.writer(g, delimiter="\t", lineterminator="\n")
        keys = ["speed", "order", "target", "seed", "begin"]
        columns = [p+k for k in SPLITS for p in "ns"]
        out.writerow(keys+["final"]+columns+" original continuation before after counts obs xyz last rng centers".split())
        track.writerow(keys+"step U P heldU heldP attachU attachP converted".split())
        cases = [(*k, "123", 2) for k in product(("1", "25"), ("UP", "PU"), (d for d in TARGETS if d != "far"))]
        cases.extend(("25", order, d, "832", 8) for order, d in product(("UP", "PU"), ("up", "east", "north", "south")))
        for key in cases:
            print(*key, flush=True)
            result = measure(key, track)
            print(*result[:17], flush=True)
            out.writerow([*key, *result])
            f.flush()
            g.flush()
