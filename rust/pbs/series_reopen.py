"""Two separate stops and restarts with three ordered conversions."""
import csv
from hashlib import sha256
from itertools import product

from explicit_rates import (root, rust, cpp, invoke, outputs, native_outputs, rows, compare,
                            returned, stop)
from plane_series import setup, inspect

EDITS = ("middle", "active", "offR", "onR")


def measure(params, steps):
    order, label, seed = params
    folder = root/"-".join(params)
    lift = setup(folder, 3, *params)
    for name, value in (("offR", "0"), ("onR", "1e7")):
        (folder/name).write_text("start reactions\nsyn(pi) + pip2(head~Q) -> syn(pi) + pip2(head~R)\n"
                                 f"onRate3Dka = {value}\nend reactions\n")
    start = ["-s", seed, "-c", "coords"]
    model = ["-f", "model.inp"]

    def solve(tag, src, count, end, writer=None):
        cmd = [rust, *model, "--until", str(end), "--export-cpp", "--serial-neighbors", "--out", tag]
        for edit in EDITS[:count]:
            cmd += ["-a", edit]
        if src is None:
            cmd += start
        elif writer is None:
            cmd += ["-r", src+"/restart.rsdat"]
        else:
            restart, state = (("RESTARTS/restart1.dat", "RESTARTS/rng_state1") if src == "cpp"
                              else (src+"/restart.dat", src+"/rng_state"))
            cmd += ["--import-cpp", restart, "--cpp-rng", state, "--cpp-stage", str(writer)]
        code = invoke(folder, tag, cmd)
        if code:
            print(tag, (folder/(tag+".log")).read_text().splitlines()[-1], flush=True)
            assert writer is not None, (params, tag, code)
            return "exit-"+str(code)
        return "ok"

    solve("parent", None, 0, 1)
    solve("one", "parent", 1, 1)
    solve("two", "one", 2, 1)
    solve("pair", "parent", 2, 2)
    solve("paused", "pair", 3, 2)
    solve("open", "paused", 4, 2)
    solve("direct", "pair", 4, 10)
    solve("cut", "open", 4, 4)
    solve("tail", "cut", 4, 10)
    direct = folder/"direct"
    final = compare(folder/"tail", direct, ("restart.rsdat", "final_coords.xyz", "rng_state"))
    splits = []
    for dest, sources, count, end in (("pair", ("parent", "one", "two"), 2, 2),
                                      ("direct", ("pair", "paused", "open"), 4, 10),
                                      ("tail", ("cut",), 4, 10)):
        for src, writer in zip(sources, range(count+1-len(sources), count+1)):
            for prefix, stage, keys in (("n", None, native_outputs), ("s", writer, outputs)):
                tag = prefix+src
                code = solve(tag, src, count, end, stage)
                splits.append(code if code != "ok" else compare(folder/dest, folder/tag, keys))

    code = invoke(folder, "cpp", [cpp, *model, *start])
    incoming = ("stock-"+str(code)) if code else solve("incoming", "cpp", 2, 2, 0)
    second = "skipped"
    if incoming == "ok":
        incoming = compare(folder/"pair", folder/"incoming")
        solve("from_stock", "incoming", 4, 10)
        second = compare(direct, folder/"from_stock")
    back = [returned(folder, tag, step, seed, begin=2) for tag, step in (("open", 2), ("cut", 4))]
    prior = 0
    for tag, begin, end in (("pair", 1, 2), ("direct", 2, 10)):
        copies, obs = (rows(folder/tag, key) for key in outputs[:2])
        assert len(copies) == len(obs) == end-begin+2
        for t, (row, values) in enumerate(zip(copies[1:], obs[1:]), begin):
            current, counters = inspect(dict(zip(copies[0], row)), dict(zip(obs[0], values)),
                                        3, label, prior, t)
            if tag == "direct" and t == 2:
                assert prior == current
                continue
            steps.writerow([*params, t, current, *counters])
            prior = current
    layouts = [(folder/tag/"restart.rsdat").read_text().split()[1]
               for tag in ("parent", "one", "two", "pair", "paused", "open", "cut", "direct")]
    return [",".join(layouts), final, *splits, incoming, second, *back, prior,
            *(sha256((direct/k).read_bytes()).hexdigest() for k in outputs), f"{lift:.3f}"]


if __name__ == "__main__":
    if not __debug__ or stop != "stop":
        raise SystemExit("use the stop schedule and enable assertions")
    with (root/"reopen.tsv").open("w") as f, (root/"reopen_events.tsv").open("w") as g:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        steps = csv.writer(g, delimiter="\t", lineterminator="\n")
        keys = "order label seed".split()
        splits = [mode+part for part in "parent one two pair paused open cut".split() for mode in "ns"]
        out.writerow(keys+["versions", "final"]+splits+
                     "incoming continued return2 return4 state counts obs xyz last rng floor_lift_nm".split())
        steps.writerow(keys+"step state pip2P visitQ visitR".split())
        for params in product(("forward", "reverse"), ("distinct", "shared", "silent"), ("123", "17", "832")):
            print(*params, flush=True)
            result = measure(params, steps)
            out.writerow([*params, *result])
            f.flush()
            g.flush()
            print(*result[:21], flush=True)
