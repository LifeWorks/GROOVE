"""Follow mixed initial plane states through MPI ownership changes."""
import csv
from itertools import product
import os

from domain_plane import compare, configure, root, FIELDS
from plane_initial import joined, orders, population, setup

converge = os.environ.get("PLANE_JOIN", "0") == "1"


def prepare(version, order, first, label):
    folder = root/f"{order}-{first}-{label}"
    setup(folder, order, label, "123", join=first if converge else None)
    return configure(folder, version, ("middle", "active"))


def inspect(data, version, order, label, floor, start, end):
    frames = {t: {} for t in range(start, end+1)}
    for line in data["domains"]:
        t, index, kind, _, _, z, _, sites = line.split("\t")
        if kind != "0":
            continue
        assert abs(float(z)-floor) <= 1e-8
        point = int(index)
        frame = frames[int(t)]
        assert point not in frame and "|" not in sites
        site = sites.split(",")
        assert site[4] == "-" and site[3] in ("0", "1", "2")
        frame[point] = population[int(site[3])]
    counts = list(csv.DictReader(data["counts"]))
    obs = list(csv.DictReader(data["observables"]))
    assert len(counts) == len(frames) and len(obs) == len(frames)-int(start == 0)
    result = []
    previous = order
    for step, frame in frames.items():
        assert sorted(frame) == list(range(len(order)))
        states = "".join(frame[i] for i in range(len(order)))
        if step == 0:
            assert states == order
        if converge:
            assert all(now in (old, "P") for old, now in zip(previous, states))
        else:
            assert states[1:] == order[1:] and population.index(states[0]) >= population.index(previous[0])
        sizes = [states.count(s) for s in population]
        copies = counts[step-end-1]
        assert [int(copies[f"pip2(head~{s})"]) for s in population] == sizes
        first = order.count("U")-sizes[0]
        second = order.count("Q")-sizes[2] if converge else sizes[2]-order.count("Q")
        a = b = 0
        if step:
            values = obs[step-end-1]
            assert ("otherP" in values) == (label == "distinct")
            a = int(values["pip2P"])
            b = int(values.get("otherP", 0))
            assert a == first+second*(label == "shared") and b == second*(label == "distinct")
        result.append([step, states, *sizes, first, second, a, b])
        previous = states
    return result


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    with (root/"domain_initial.tsv").open("w") as f, (root/"initial_events.tsv").open("w") as g:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        steps = csv.writer(g, delimiter="\t", lineterminator="\n")
        keys = "rate version order catalyst label part".split()
        out.writerow(keys + ("grid threads start end edits regions associations cross releases migrated "
                             "migrated_linked replays rounds bytes max_bonds").split() + FIELDS)
        steps.writerow(keys + "step states U P Q first second pip2P otherP".split())
        alignments = ("first", "both") if converge else (None,)
        for order, label, alignment in product(joined if converge else orders, ("distinct", "shared", "silent"), alignments):
            catalyst = alignment or ("syn" if order.startswith("U") else "alt")
            compare((44, order, catalyst, label), out, steps, prepare, inspect)
            f.flush()
            g.flush()
