"""Grow the conversion graph at a checkpoint which contains a visited site."""
import csv
from hashlib import sha256
from itertools import product
import re

from explicit_rates import root, rows, outputs, stop
from plane_add import compare_cuts
from plane_cascade import prepare_cascade


def prepare(folder, first, label, gap, batch):
    prepare_cascade(folder, first, label, "123", gap)
    plane = folder/"pip2.mol"
    plane.write_text(plane.read_text().replace("head~U~P~Q", "head~U~P~Q~R~S"))
    source = (folder/"syn.mol").read_text()
    tail = (folder/"model.inp").read_text().split("### SYN - PIP2 ###")[1]
    template = tail.split("alt(pi)")[0]
    assert template.count("->") == 2 and "observeLabel = pip2P" in template
    order = "PQ" if first == "syn" else "QP"
    branches = [("third", order[0], "R"), ("last", order[1], "S")]
    edits = ["middle"]
    groups = [branches] if batch == "together" else [[b] for b in branches]
    for n, members in enumerate(groups, 1):
        name = f"add{n}"
        edits.append(name)
        body = ["start molecules"]
        rules = ["start reactions"]
        for kind, initial, target in members:
            (folder/f"{kind}.mol").write_text(source.replace("= syn", "= "+kind))
            body.append(f"{kind} : 1")
            observed = {"distinct": f"observeLabel = {kind}P", "shared": "observeLabel = pip2P",
                        "silent": ""}[label]
            values = iter((initial, target))
            rule, count = re.subn(r"head~[UPQ]", lambda _: "head~"+next(values), template)
            assert count == 2
            rules.append(rule.replace("syn(", kind+"(").replace("observeLabel = pip2P", observed))
        (folder/name).write_text("\n".join([*body, "end molecules", *rules, "end reactions", ""]))
    return [*edits, "active"]


def measure(first, label, gap, batch, steps):
    folder = root/"-".join((first, label, gap, batch))
    edits = prepare(folder, first, label, gap, batch)
    versions, cuts, incoming, early, late = compare_cuts(folder, "123", edits, layered=True)
    direct = folder/"direct"
    copies, observed = (rows(direct, k) for k in outputs[:2])
    assert len(copies) == len(observed) == 11
    assert copies[0][1:6] == [f"pip2(head~{k})" for k in "UPQRS"]
    previous = set()
    for t, (row, obs) in enumerate(zip(copies[1:], observed[1:]), 1):
        states = list(map(int, row[1:6]))
        assert states[0] == 0 and sum(states) == 1 and min(states) >= 0
        _, p, q, r, s = states
        second = (q if first == "syn" else p)+s
        assert not (t == 1 and (second or r))
        syn, alt = (1, second) if first == "syn" else (second, 1)
        visits = [syn, alt, r, s]
        current = {i for i, v in enumerate(visits) if v}
        assert previous <= current and len(current-previous) <= 1
        previous = current
        values = dict(zip(observed[0], obs))
        columns = ("pip2P", "otherP", "thirdP", "lastP")
        assert all((k in values) == (label == "distinct") for k in columns[1:])
        counters = [int(values.get(k, 0)) for k in columns]
        expected = visits if label == "distinct" else [sum(visits) if label == "shared" else syn, 0, 0, 0]
        assert counters == expected, (folder, t, counters, expected)
        steps.writerow([stop, first, label, gap, batch, t, *states, second, *counters])
    return [",".join(versions), cuts, cuts, incoming, early, late, second, r, s,
            *(sha256((direct/key).read_bytes()).hexdigest() for key in outputs),
            sha256((folder/"coords").read_bytes()).hexdigest()]


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    with (root/"added.tsv").open("w") as f, (root/"events.tsv").open("w") as g:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        steps = csv.writer(g, delimiter="\t", lineterminator="\n")
        keys = "rate first label gap batch".split()
        out.writerow(keys + ("prefixes native serial incoming return1 return4 second R S counts observables "
                             "xyz last rng centers").split())
        steps.writerow(keys + "step U P Q R S second pip2P otherP thirdP lastP".split())
        for params in product(("syn", "alt"), ("distinct", "shared", "silent"), ("1.005", "1.5"),
                              ("together", "split")):
            print(stop, *params, flush=True)
            result = measure(*params, steps)
            out.writerow([stop, *params, *result])
            f.flush()
            g.flush()
            print(*result[:9], flush=True)
