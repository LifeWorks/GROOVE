"""One soluble catalytic site can act on several successive substrates."""
import csv
from itertools import product

from explicit_rates import root, prepare, align, run, rows, outputs, stop

FIRST = "syn(pi) + pip2(head~U) -> syn(pi) + pip2(head~P)"


def setup(folder, length, order, label, seed):
    prepare(folder, 19, "switch")
    states = "UPQR"[:length+1]
    path = folder/"pip2.mol"
    path.write_text(path.read_text().replace("head~U~P", "head~"+"~".join(states)))
    rules = []
    for i, (source, target) in enumerate(zip(states, states[1:])):
        expr = f"syn(pi) + pip2(head~{source}) -> syn(pi) + pip2(head~{target})"
        obs = "observeLabel = pip2P"
        if i and label != "shared":
            obs = "observeLabel = visit"+target if label == "distinct" else ""
        rules.append((expr, obs))
    if order == "reverse":
        rules.reverse()
    model = folder/"model.inp"
    text = model.read_text()
    body = text.split("### SYN - PIP2 ###")[1].split("### SYN - AP2 ###")[0]
    assert body.count(FIRST) == body.count("observeLabel = pip2P") == 1
    model.write_text(text.replace(body, "".join(body.replace(FIRST, expr).replace("observeLabel = pip2P", obs)
                                                 for expr, obs in rules)))
    for filename in ("middle", "active"):
        path = folder/filename
        text = path.read_text()
        pos = text.index(FIRST)
        section = "\n".join(text[pos:].splitlines()[:2])
        assert "onRate3Dka" in section
        path.write_text(text.replace(section, "\n".join(section.replace(FIRST, expr) for expr, _ in rules)))
    return align(folder, 19, "switch", seed) if seed != "123" else 0.


def inspect(copies, observations, length, label, prior, t):
    states = "UPQR"[:length+1]
    occupied = [int(copies[f"pip2(head~{s})"]) for s in states]
    assert sum(occupied) == 1 and min(occupied) >= 0
    current = occupied.index(1)
    assert prior <= current <= min(prior+1, t)
    assert current or t != 1
    counters = [int(observations.get(k, 0)) for k in ("pip2P", "visitQ", "visitR")]
    assert all((k in observations) == (label == "distinct" and length >= i)
               for i, k in enumerate(("visitQ", "visitR"), 2))
    expected = [current if label == "shared" else int(current > 0),
                int(label == "distinct" and current >= 2), int(label == "distinct" and current >= 3)]
    assert counters == expected
    return current, counters


def measure(params, steps):
    length, order, label, seed = params
    name = "-".join(map(str, params))
    folder = root/name
    lift = setup(folder, *params)
    history = run(44, name, seed, (folder, lift))
    copies, obs = [rows(folder/"direct", file) for file in outputs[:2]]
    assert len(copies) == len(obs) == 11
    current = 0
    for t, (row, values) in enumerate(zip(copies[1:], obs[1:]), 1):
        current, counters = inspect(dict(zip(copies[0], row)), dict(zip(obs[0], values)), length, label, current, t)
        steps.writerow([stop, *params, t, current, *counters])
    return [*history, current]


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    with (root/"series.tsv").open("w") as f, (root/"events.tsv").open("w") as g:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        steps = csv.writer(g, delimiter="\t", lineterminator="\n")
        keys = "rate length order label seed".split()
        out.writerow(keys + ("parent middle active cut final native serial incoming return1 return4 counts "
                             "observables xyz last rng centers floor_lift_nm state").split())
        steps.writerow(keys + "step state pip2P visitQ visitR".split())
        for params in product((2, 3), ("forward", "reverse"), ("distinct", "shared", "silent"),
                              ("123", "17", "832")):
            print(stop, *params, flush=True)
            result = measure(params, steps)
            out.writerow([stop, *params, *result])
            f.flush()
            g.flush()
            print(*result[:10], result[-1], flush=True)
