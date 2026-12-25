"""Repeated template additions between two explicit plane rate files."""
import csv
from hashlib import sha256
from itertools import product

from explicit_rates import (root, rust, cpp, invoke, prepare, align, stop, rows,
                            outputs, native_outputs, compare, returned)


def setup(folder, case, seed, batch, labels):
    prepare(folder, 19, case)
    lift = align(folder, 19, case, seed) if seed != "123" else 0.
    source = (folder/"syn.mol").read_text()
    model = (folder/"model.inp").read_text()
    template = model.split("### SYN - PIP2 ###")[1].split("end reactions")[0]
    groups = [["alt", "third"]] if batch == "together" else [["alt"], ["third"]]
    additions = []
    for indices, names in enumerate(groups, 1):
        name = f"batch{indices}"
        body = ["start molecules"]
        rules = ["start reactions"]
        for kind in names:
            (folder / f"{kind}.mol").write_text(source.replace("= syn", "= "+kind))
            body.append(f"{kind} : 1")
            label = {"distinct": f"observeLabel = {kind}P", "shared": "observeLabel = pip2P", "silent": ""}[labels]
            rules.append(template.replace("syn(", kind+"(").replace("observeLabel = pip2P", label))
        (folder / name).write_text("\n".join([*body, "end molecules", *rules, "end reactions", ""]))
        additions.append(name)
    return lift, ["middle", *additions, "active"]


def solve(folder, seed, edits, dest, source, end, serial=False):
    cmd = [rust, "-f", "model.inp", "--serial-neighbors", "--until", str(end), "--export-cpp", "--out", dest]
    for edit in edits:
        cmd += ["-a", edit]
    if not source:
        cmd += ["-s", seed, "-c", "coords"]
    elif source == "cpp":
        cmd += ["--import-cpp", "RESTARTS/restart1.dat", "--cpp-rng", "RESTARTS/rng_state1"]
    elif serial:
        cmd += ["--import-cpp", source+"/restart.dat", "--cpp-rng", source+"/rng_state"]
    else:
        cmd += ["-r", source+"/restart.rsdat"]
    rc = invoke(folder, dest, cmd)
    assert not rc or source == "cpp", (folder, dest, rc)
    return rc


def layers(folder):
    head, meta, *_ = (folder/"restart.rsdat").read_text().splitlines()
    kind = head.split()[1]
    return kind + ("-"+meta.split()[1] if kind == "44" else "")


def run(case, seed, batch, labels):
    folder = root / "-".join((case, seed, batch, labels))
    lift, edits = setup(folder, case, seed, batch, labels)
    history = compare_cuts(folder, seed, edits)
    return check_single(folder, case, seed, batch, labels, lift, history)


def compare_cuts(folder, seed, edits, layered=False):
    solve(folder, seed, [], "parent", None, 1)
    solve(folder, seed, edits, "direct", "parent", 10)
    direct = folder/"direct"
    sources = ["parent"]
    for i in range(1, len(edits)+1):
        tag = f"prefix{i}"
        solve(folder, seed, edits[:i], tag, sources[-1], 1)
        sources.append(tag)
    versions = [layers(folder/s) for s in sources]
    prefix = "44-" if layered else ""
    assert versions[0] == prefix+"19" and versions[1] in (prefix+"19", prefix+"49")
    assert all(v in ("44-19", "44-49") for v in versions[2:])
    assert layers(direct) == "44-19"
    for source in sources:
        for serial in (False, True):
            tag = ("s" if serial else "n") + source
            solve(folder, seed, edits, tag, source, 10, serial)
            verdict = compare(direct, folder/tag, outputs if serial else native_outputs)
            assert verdict == "ok", (folder, tag, verdict)
    solve(folder, seed, edits, "cut", sources[-1], 4)
    solve(folder, seed, edits, "tail", "cut", 10)
    solve(folder, seed, edits, "serial", "cut", 10, True)
    assert (folder/"tail/restart.rsdat").read_bytes() == (direct/"restart.rsdat").read_bytes()
    assert compare(folder/"tail", folder/"serial") == "ok"
    rc = invoke(folder, "cpp", [cpp, "-f", "model.inp", "-s", seed, "-c", "coords"])
    if rc:
        incoming = "exit-"+str(rc)
    elif solve(folder, seed, edits, "incoming", "cpp", 10):
        incoming = "import"
    else:
        incoming = compare(direct, folder/"incoming")
    early = returned(folder, sources[-1], 1, seed)
    late = returned(folder, "cut", 4, seed)
    return versions, len(sources)+1, incoming, early, late


def check_single(folder, case, seed, batch, labels, lift, history):
    versions, cuts, incoming, early, late = history
    direct = folder/"direct"
    copies, obs = (rows(direct, k) for k in outputs[:2])
    assert len(copies) == len(obs) == 11
    p = copies[0].index("pip2(head~P)")
    converted = [int(r[p]) for r in copies[1:]]
    assert converted == sorted(converted) and set(converted) <= {0, 1}
    selected = [i for i, name in enumerate(obs[0]) if name in ("pip2P", "altP", "thirdP")]
    assert len(selected) == (3 if labels == "distinct" else 1)
    for row, value in zip(obs[1:], converted):
        total = sum(int(row[i]) for i in selected)
        assert total == value or (labels == "silent" and 0 <= total < value)
    return [stop, case, seed, batch, labels, ",".join(versions), cuts, cuts,
            converted[0], converted[-1], incoming, early, late,
            *(sha256((direct/key).read_bytes()).hexdigest() for key in outputs),
            sha256((folder/"coords").read_bytes()).hexdigest(), f"{lift:.3f}"]


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    with (root/"plane_add.tsv").open("w") as f:
        writer = csv.writer(f, delimiter="\t", lineterminator="\n")
        writer.writerow(("edit case seed batch labels prefixes native serial initial final "
                         "incoming return1 return4 counts observables xyz last rng centers floor_lift_nm").split())
        for params in product(("switch", "plane", "survive", "side", "release"), ("123", "17"),
                              ("together", "split"), ("distinct", "shared", "silent")):
            print(*params, flush=True)
            data = run(*params)
            writer.writerow(data)
            f.flush()
            print(*data[5:13], flush=True)
