"""Replay both routes at an identical substrate and product, with two edits."""
import csv
from itertools import product
from math import ceil, dist

from explicit_rates import invoke, outputs, root, rows, run, rust, stop
from plane_cascade import second_import
from plane_routes import distance, frames, setup_route


def local_probe(folder, seed, tag):
    cmd = [rust, "-f", "model.inp", "-s", seed, "-c", "coords", "--serial-neighbors",
           "--until", "1", "--out", tag]
    assert invoke(folder, tag, cmd) == 0
    return frames(folder/tag)[:2]


def xyz(frame, i):
    return [float(x) for x in frame[i+2].split()[1:]]


def prepare(folder, first, label, branch, order, seed):
    direct = branch == "shortcut"
    lift = setup_route(folder, first, label, seed, order, direct, rate="10000000" if direct else "0")
    extra = 0.
    if not direct:
        initial, old = local_probe(folder, seed, "local")
        site, tip = xyz(old, 1), xyz(old, 18)
        shift = [a-b for a, b in zip(site, tip)]
        shift[2] += 1.005
        bottom = min(xyz(initial, i)[2] for i in (16, 17, 18))
        extra = max(0, ceil((xyz(initial, 0)[2]+0.001-bottom-shift[2])*1000))/1000
        shift[2] += extra
        path = folder/"coords"
        lines = path.read_text().splitlines()
        start = xyz(initial, 16)
        lines[-1] = lines[-1][:30]+"".join(f"{x+d:8.3f}" for x, d in zip(start, shift))
        path.write_text("\n".join(lines)+"\n")
    return lift, extra


def measure(params, states):
    first, label, branch, order, seed = params
    direct = branch == "shortcut"
    name = "-".join(params[:-1])
    folder = root/f"{name}-{seed}"
    lift, extra = prepare(folder, *params)
    record = run(44, name, seed, (folder, lift+extra))
    result = second_import(folder) if not record[7].startswith("exit-") else "unavailable"
    old = frames(folder/"parent")[1]
    d = dist(xyz(old, 1), xyz(old, 15)) if direct else distance(old)
    copies, seen = [rows(folder/"direct", field) for field in outputs[:2]]
    assert len(copies) == len(seen) == 11
    previous = 0
    for t, (values, labels) in enumerate(zip(copies[1:], seen[1:]), 1):
        u, p, q = map(int, values[1:4])
        assert u == 0 and p+q == 1 and min(p, q) == 0
        done = q if first == "syn" else p
        assert done >= previous and (t > 1 or done == direct)
        previous = done
        syn, alt = (0, 0) if direct else (1, done) if first == "syn" else (done, 1)
        totals = dict(zip(seen[0], labels))
        a, b, c = [int(totals.get(s, 0)) for s in ("pip2P", "otherP", "shortcut")]
        assert a == syn+(alt+int(direct))*(label == "shared")
        assert b == alt*(label == "distinct") and c == int(direct and label == "distinct")
        states.writerow([*params, stop, t, u, p, q, int(direct), syn, alt, a, b, c])
    return [*record, result, format(extra, ".3f"), format(d, ".12f"), previous]


if __name__ == "__main__":
    with (root/"routes.tsv").open("w") as f, (root/"route_steps.tsv").open("w") as g:
        main = csv.writer(f, delimiter="\t", lineterminator="\n")
        events = csv.writer(g, delimiter="\t", lineterminator="\n")
        prefix = "first label branch order seed edit "
        main.writerow((prefix+"parent middle active cut final native serial incoming return1 return4 counts "
                       "observables xyz last rng centers lift incoming2 adjustment actual done").split())
        events.writerow((prefix+"step U P Q direct syn alt pip2P otherP shortcut").split())
        for key in product(("syn", "alt"), ("distinct", "shared", "silent"),
                           ("via", "shortcut"), ("first", "last"), ("123", "17", "832")):
            print(*key, stop, flush=True)
            result = measure(key, events)
            print(*result[5:10], *result[-4:], flush=True)
            main.writerow([*key, stop, *result])
            f.flush()
            g.flush()
