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


def prepare(folder, order, target):
    setup(folder, order, "123", target)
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
        engaged = int(step < 4)
        assert values == [0, 1-engaged, 0, engaged] and observed == [0, engaged, 1], (key, step, values, observed)


def measure(key, track):
    speed, order, target = key
    os.environ["ANCHOR_DIFFUSION"] = speed
    folder = root/"-".join(key)
    prepare(folder, order, target)
    model = ["-f", "model.inp"]
    start = ["-s", "123", "-c", "coords"]

    def solve(tag, source, count, end, writer=None):
        cmd = [rust, *model, "--serial-neighbors", "--export-cpp", "--until", str(end), "--out", tag]
        for edit in EDITS[:count]:
            cmd += ["-a", edit]
        if source is None:
            cmd += start
        elif writer is None:
            cmd += ["-r", source+"/restart.rsdat"]
        else:
            files = (("RESTARTS/restart2.dat", "RESTARTS/rng_state2") if source == "cpp" else
                     (source+"/restart.dat", source+"/rng_state"))
            cmd += ["--import-cpp", files[0], "--cpp-rng", files[1], "--cpp-stage", str(writer)]
        rc = invoke(folder, tag, cmd)
        if rc:
            print(tag, (folder/(tag+".log")).read_text().splitlines()[-1], flush=True)
            assert writer is not None, (key, tag)
        return "exit-"+str(rc) if rc else "ok"

    solve("held", None, 0, 2)
    solve("u", "held", 1, 2)
    solve("moved", "held", 1, 3)
    solve("freeze", "moved", 2, 3)
    solve("open", "freeze", 3, 3)
    solve("direct", "moved", 3, 10)
    solve("cut", "open", 3, 4)
    solve("tail", "cut", 3, 10)
    direct = folder/"direct"
    state(folder/"moved", 2, 3, key, track, 2)
    state(direct, 3, 10, key, track, 4)
    final = compare(direct, folder/"tail", ("restart.rsdat", "rng_state", "final_coords.xyz"))
    results = []
    for source, writer, dest, count, end in zip(SPLITS, (0, 1, 1, 2, 3, 3),
            ("moved", "moved", "direct", "direct", "direct", "tail"),
            (1, 1, 3, 3, 3, 3), (3, 3, 10, 10, 10, 10)):
        for prefix, stage, files in (("n", None, native_outputs), ("s", writer, outputs)):
            tag = prefix+source
            status = solve(tag, source, count, end, stage)
            results.append(status if status != "ok" else compare(folder/dest, folder/tag, files))
    rc = invoke(folder, "cpp", [cpp, *model, *start])
    original = "stock-"+str(rc) if rc else solve("stock", "cpp", 1, 3, 0)
    continuation = "skipped"
    if original == "ok":
        original = compare(folder/"moved", folder/"stock")
        solve("later", "stock", 3, 10)
        continuation = compare(direct, folder/"later")
    back = [returned(folder, tag, step, "123", begin=3) for tag, step in (("open", 3), ("cut", 4))]
    return [final, *results, original, continuation, *back,
            *(sha256((direct/k).read_bytes()).hexdigest() for k in outputs),
            sha256((folder/"coords").read_bytes()).hexdigest()]


if __name__ == "__main__":
    if not __debug__ or stop != "stop":
        raise SystemExit("require assertions and the stop schedule")
    with (root/"release.tsv").open("w") as f, (root/"release_events.tsv").open("w") as g:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        track = csv.writer(g, delimiter="\t", lineterminator="\n")
        keys = ["speed", "order", "target"]
        columns = [p+k for k in SPLITS for p in "ns"]
        out.writerow(keys+["final"]+columns+" original continuation back3 back4 counts obs xyz last rng centers".split())
        track.writerow(keys+"step U P heldU heldP attachU attachP converted".split())
        for key in product(("1", "25"), ("UP", "PU"), (k for k in TARGETS if k != "far")):
            print(*key, flush=True)
            result = measure(key, track)
            print(*result[:17], flush=True)
            out.writerow([*key, *result])
            f.flush()
            g.flush()
