"""Converted explicit points can remain bound across a regional restart."""
import csv
from itertools import product
from math import ceil, dist
import os

from anchor_release import prepare, BOND, EDITS
from domain_assemblies import root, run, table
from domain_plane import compare, configure, FIELDS

U, PAUSE, RELEASE = ("+".join(EDITS[:i]) for i in range(1, 4))
LAYOUTS = (
    ("one", "1x1x1", 1, 0, 2, None, ""),
    ("four", "2x2x1", 1, 0, 2, None, ""),
    ("edit", "1x1x2", 2, 2, 2, "four", U),
    ("held", "1x1x1", 1, 2, 3, "one", U),
    ("held_many", "2x1x2", 1, 2, 3, "edit", U),
    ("paused", "1x3x1", 1, 3, 3, "held_many", PAUSE),
    ("open", "1x2x1", 2, 3, 3, "paused", RELEASE),
    ("full", "1x1x1", 1, 3, 10, "held", RELEASE),
    ("advanced", "2x2x1", 1, 3, 10, "open", RELEASE),
    ("tail", "1x3x1", 1, 5, 10, "advanced", RELEASE))
EQUAL = dict(four="one", held_many="held", advanced="full")


def point(row, slot):
    xyz = [float(row[k]) for k in "xyz"]
    delta = list(map(float, row["sites"].split("|")[slot].split(",")[:3]))
    return [x+d for x, d in zip(xyz, delta)]


def setup(version, name, order, label):
    folder = root/f"{order}-{name}"
    os.environ["ANCHOR_DIFFUSION"] = "1"
    prepare(folder, order, "far")
    params = configure(folder, version, EDITS)
    path = folder/"coords"
    lines = path.read_text().splitlines()
    offset = {"boundary": -0.6, "moving": -0.2}.get(name, 0)
    gap = 20. if name == "far" else 1.005
    for i, line in enumerate(lines):
        lines[i] = line[:30]+f"{float(line[30:38])+offset:8.3f}"+line[38:]
    lines[1] = lines[1][:30]+f"{-60+offset:8.3f}{0.:8.3f}{0.:8.3f}"
    path.write_text("\n".join(lines)+"\n")
    for tag in ("probe", "local"):
        dest, _ = run(folder, 0, 1, tag, "1x1x1", 1)
        rows = table(dest/"particles-0.tsv")
        assert [int(r["kind"]) for r in rows] == list(range(4))*2
        base = [float(rows[1][k]) for k in "xyz"]
        plane, tip = point(rows[4], 0), point(rows[5], 0)
        plane[2] += gap
        center = [x+p-y for x, p, y in zip(base, plane, tip)]
        bottom = min(point(rows[1], j)[2] for j in range(3))+center[2]-base[2]
        center[2] += max(0, ceil((params[2]+0.001-bottom)*1000))/1000
        # Projection onto the step-one position can move the *initial*
        # head contact inside sigma. Correct in the tangent plane after
        # rounding, checking the second pair of free sites as well.
        center = [round(x, 3) for x in center]
        def separation(slot, peer, shift):
            tip = [x-y+z for x, y, z in zip(point(rows[1], slot), base, center)]
            tip[1] += shift
            return dist(tip, peer)

        for tick in range(4001):
            dy = tick / 1000
            head = separation(0, point(rows[0], 0), dy)
            side = separation(2, point(rows[3], 0), dy)
            if min(head, side) >= 1.001:
                break
        else:
            raise ValueError("could not separate both initial contacts")
        center[1] += dy
        print(folder.name, tag, "shift", dy, "head", head, "side", side, flush=True)
        lines[1] = lines[1][:30]+"".join(f"{x:8.3f}" for x in center)
        path.write_text("\n".join(lines)+"\n")
    return params


def inspect(data, version, name, label, floor, start, end):
    frames = {t: {} for t in range(start, end+1)}
    for line in data["domains"]:
        t, idx, kind, x, y, z, owner, sites = line.split("\t")
        frames[int(t)][int(kind)] = dict(x=x, y=y, z=z, sites=sites, idx=idx)
    counts = list(csv.DictReader(data["counts"]))
    labels = list(csv.DictReader(data["observables"]))
    assert len(labels) == end-max(0, start-1) and len(counts) >= len(labels)
    result = []
    for t, frame in frames.items():
        assert set(frame) == {0, 1, 2, 3}
        plane, adapter = frame[0], frame[1]
        assert abs(float(plane["z"])-floor) <= 1e-8
        site = plane["sites"].split(",")
        converted, bound = int(site[3]), int(site[4] != "-")
        if bound:
            assert site[4:] == [adapter["idx"], "0"] and 1 < t < 4 and name != "far"
        assert converted == int(t > 0)
        if t:
            c, v = counts[t-end-1], labels[t-end-1]
            assert [int(c[k]) for k in ("pip2(head~U)", "pip2(head~P)", BOND.format("U"),
                                         BOND.format("P"))] == [0, 1-bound, 0, bound]
            assert [int(v[k]) for k in ("pip2P", "attachU", "attachP")] == [1, 0, bound]
        gap = dist(point(plane, 0), point(adapter, 0))
        side = dist(point(adapter, 2), point(frame[3], 0))
        if t == 0:
            assert min(gap, side) >= 1.001
        result.append([t, converted, bound, f"{gap:.9f}", f"{side:.9f}"])
    return result


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    with (root/"domain_anchors.tsv").open("w") as f, (root/"anchor_events.tsv").open("w") as g:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        track = csv.writer(g, delimiter="\t", lineterminator="\n")
        keys = "rate version case order label part".split()
        out.writerow(keys+("grid threads start end edits regions associations cross releases migrated "
                           "migrated_linked replays rounds bytes max_bonds").split()+FIELDS)
        track.writerow(keys+"step converted bound head side".split())
        layouts, equal = LAYOUTS, EQUAL
        cases = ("near", "boundary", "far")
        if os.environ.get("ANCHOR_MIGRATION", "0") == "1":
            cases = ("moving",)
            layouts += (
                ("straight", "1x1x1", 1, 0, 3, None, ""),
                ("travel", "2x2x1", 1, 0, 3, None, ""),
                ("release", "2x1x1", 2, 3, 10, "travel", RELEASE),
            )
            equal = dict(equal, travel="straight", release="full")
        for params in product((19,), cases, ("UP", "PU"), ("distinct",)):
            saved = compare(params, out, track, setup, inspect, layouts, equal)
            if "travel" in saved:
                # A different U off-rate is irrelevant while P is bound.
                direct = saved["travel"]["domains"]
                assert direct[:12] == saved["four"]["domains"]
                assert direct[8:] == saved["held_many"]["domains"]
            f.flush()
            g.flush()
