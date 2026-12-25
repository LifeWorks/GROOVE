"""Restore both paths from U to a common product on different domain grids."""
import csv
from functools import partial
from itertools import product
from math import dist

from domain_assemblies import root, table
from domain_cascade import position, position_second
from domain_plane import compare, configure, FIELDS
from plane_cascade import setup_cascade
from plane_routes import setup_route, shortcut


def setup(version, case, first, label):
    folder = root/f"{first}-{label}-{case}"
    branch, order = case.split("-")
    if branch == "shortcut":
        setup_route(folder, first, label, "123", order, True, rate="10000000")
        return configure(folder, version, ("middle", "active"))
    setup_cascade(folder, first, label, "123")
    shortcut(folder, first, label, order, False, "0")
    return position_second(folder, version, first, "1.005")


def inspect(first, result, version, case, label, floor, start, end):
    plane = [line.split("\t") for line in result["domains"] if line.split("\t")[2] == "0"]
    assert [int(r[0]) for r in plane] == list(range(start, end+1))
    counts = list(csv.DictReader(result["counts"]))
    observed = list(csv.DictReader(result["observables"]))
    assert len(observed) == end-max(0, start-1) and len(counts) >= len(observed)
    states = []
    direct = case.startswith("shortcut-")
    for line in plane:
        t = int(line[0])
        assert abs(float(line[5])-floor) <= 1e-8
        site = line[-1].split(",")
        u, p, q = [int(site[3] == str(i)) for i in range(3)]
        assert site[4] == "-" and u == int(t == 0) and u+p+q == 1
        done = q if first == "syn" else p
        sent = int(direct and t > 0)
        assert done >= sent and (t != 1 or done == sent)
        assert not states or done >= states[-1][4]
        early, late = 1-u-sent, done-sent
        syn, alt = (early, late) if first == "syn" else (late, early)
        a = b = c = 0
        if t:
            copies, values = counts[t-end-1], observed[t-end-1]
            assert [int(copies[f"pip2(head~{k})"]) for k in "UPQ"] == [u, p, q]
            assert all((k in values) == (label == "distinct") for k in ("otherP", "shortcut"))
            a, b, c = [int(values.get(k, 0)) for k in ("pip2P", "otherP", "shortcut")]
            assert a == syn+(alt+sent)*(label == "shared")
            assert b == alt*(label == "distinct") and c == sent*(label == "distinct")
        states.append([t, u, p, q, done, sent, syn, alt, a, b, c])
    return states


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    with (root/"domain_routes.tsv").open("w") as f, (root/"route_events.tsv").open("w") as g, \
            (root/"placements.tsv").open("w") as h:
        out, steps, placements = [csv.writer(x, delimiter="\t", lineterminator="\n") for x in (f, g, h)]
        keys = "rate version case first label part".split()
        out.writerow(keys + ("grid threads start end edits regions associations cross releases migrated "
                             "migrated_linked replays rounds bytes max_bonds").split() + FIELDS)
        steps.writerow(keys + "step U P Q done direct syn alt pip2P otherP shortcut".split())
        placements.writerow(["first", "label", "case", "actual"])
        for first, label, branch, order in product(("syn", "alt"), ("distinct", "shared", "silent"),
                                                   ("via", "shortcut"), ("first", "last")):
            case = f"{branch}-{order}"
            print(first, label, case, flush=True)
            compare((44, case, first, label), out, steps, setup, partial(inspect, first))
            rows = table(root/f"{first}-{label}-{case}"/"one/particles-0.tsv")
            tip = rows[8] if branch == "shortcut" else rows[9]
            actual = dist(position(rows[5], 0), position(tip, 1))
            placements.writerow([first, label, case, format(actual, ".12f")])
            for output in (f, g, h):
                output.flush()
