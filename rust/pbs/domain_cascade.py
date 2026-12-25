"""Repartition a two-step explicit plane conversion across MPI ranks."""
import csv
from functools import partial
from itertools import product
from math import ceil, dist
import os

from domain_assemblies import root, run, table
from domain_plane import compare, configure, FIELDS
from plane_cascade import cycle, setup_cascade


measured = os.environ.get("CASCADE_MEASURED", "0") == "1"


def position(row, index):
    center = [float(row[k]) for k in "xyz"]
    delta = row["sites"].split("|")[index].split(",")
    return [p+float(d) for p, d in zip(center, delta[:3])]


def setup(version, gap, first, label):
    folder = root / f"{first}-{label}-{gap}"
    setup_cascade(folder, first, label, "123")
    return position_second(folder, version, first, gap)


def position_second(folder, version, first, gap):
    if measured:
        path = folder/("alt.mol" if first == "syn" else "syn.mol")
        text = path.read_text()
        assert text.count("[25.0,25.0,25.0]") == text.count("[0.5,0.5,0.5]") == 1
        path.write_text(text.replace("[25.0,25.0,25.0]", "[0.1,0.1,0.1]")
                        .replace("[0.5,0.5,0.5]", "[0.001,0.001,0.001]"))
    params = configure(folder, version, ("middle", "active"))
    dest, _ = run(folder, 0, 1, "probe", "1x1x1", 1)
    rows = table(dest/"particles-0.tsv")
    assert len(rows) == 10 and [int(r["kind"]) for r in rows] == list(range(5))*2
    plane = position(rows[5], 0)
    tip = position(rows[-1], 1)
    start = [float(rows[4][k]) for k in "xyz"]
    shift = [a-b for a, b in zip(plane, tip)]
    shift[2] += float(gap)
    bottom = min(position(rows[4], j)[2] for j in (0, 1))
    shift[2] += max(0, ceil((params[2] + 0.001 - bottom - shift[2])*1000))/1000
    path = folder/"coords"
    lines = path.read_text().splitlines()
    lines[-1] = lines[-1][:30] + "".join(f"{p+d:8.3f}" for p, d in zip(start, shift))
    path.write_text("\n".join(lines)+"\n")
    if os.environ.get("CASCADE_CALIBRATED", "0") == "1":
        assert measured
        # A far-away probe can use a different translation and rotation.
        # Repeat just the first step in the intended neighborhood.
        dest, _ = run(folder, 0, 1, "local", "1x1x1", 1)
        rows = table(dest/"particles-0.tsv")
        plane = position(rows[5], 0)
        tip = position(rows[-1], 1)
        plane[2] += float(gap)
        center = [float(rows[4][k])+p-q for k, p, q in zip("xyz", plane, tip)]
        lines[-1] = lines[-1][:30] + "".join(f"{x:8.3f}" for x in center)
        path.write_text("\n".join(lines)+"\n")
    return params


def inspect_cycle(first, prefix, result, version, gap, label, floor, start, end):
    plane = [line.split("\t") for line in result["domains"] if line.split("\t")[2] == "0"]
    assert [int(r[0]) for r in plane] == list(range(start, end+1))
    counts = list(csv.DictReader(result["counts"]))
    observed = list(csv.DictReader(result["observables"]))
    assert len(observed) == end-max(0, start-1) and len(counts) >= len(observed)
    states = []
    # At a step-five resume, count through step four using the direct
    # trajectory. Other continuations start before the second contact.
    prev, opened, closed = prefix[start-1] if start > 1 else (0, 0, 0)
    for line in plane:
        t = int(line[0])
        assert abs(float(line[5])-floor) <= 1e-8
        site = line[-1].split(",")
        u, p, q = [int(site[3] == str(i)) for i in range(3)]
        assert site[4] == "-" and u+p+q == 1 and (q if first == "syn" else p) == 0
        state = p+q
        assert t > 1 or state == t
        opened += state > prev
        closed += state < prev
        prev = state
        assert opened-closed == state
        if start == 1 and end == 10:
            assert prefix.setdefault(t, (state, opened, closed)) == (state, opened, closed)
        syn, alt = (opened, closed) if first == "syn" else (closed, opened)
        a = b = 0
        if t:
            copies, values = counts[t-end-1], observed[t-end-1]
            assert [int(copies[f"pip2(head~{k})"]) for k in "UPQ"] == [u, p, q]
            assert ("otherP" in values) == (label == "distinct")
            a, b = int(values["pip2P"]), int(values.get("otherP", 0))
            assert a == syn+alt*(label == "shared") and b == alt*(label == "distinct")
        states.append([t, u, p, q, opened, closed, a, b])
    return states


def inspect(first, result, version, gap, label, floor, start, end):
    plane = [line.split("\t") for line in result["domains"] if line.split("\t")[2] == "0"]
    assert [int(r[0]) for r in plane] == list(range(start, end+1))
    counts = list(csv.DictReader(result["counts"]))
    observed = list(csv.DictReader(result["observables"]))
    assert len(observed) == end-max(0, start-1) and len(counts) >= len(observed)
    states = []
    for line in plane:
        t = int(line[0])
        assert abs(float(line[5])-floor) <= 1e-8
        site = line[-1].split(",")
        u, p, q = [int(site[3] == str(i)) for i in range(3)]
        assert site[4] == "-" and u == int(t == 0) and u+p+q == 1
        done = q if first == "syn" else p
        assert done <= int(t > 1) and (not states or done >= states[-1][3])
        syn, alt = (1, done) if first == "syn" else (done, 1)
        a = b = 0
        if t:
            copies, values = counts[t-end-1], observed[t-end-1]
            assert [int(copies[f"pip2(head~{k})"]) for k in "UPQ"] == [u, p, q]
            assert ("otherP" in values) == (label == "distinct")
            a, b = int(values["pip2P"]), int(values.get("otherP", 0))
            assert a == syn+alt*(label == "shared") and b == alt*(label == "distinct")
        states.append([t, p, q, done, a, b])
    return states


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    with (root/"domain_cascade.tsv").open("w") as f, (root/"cascade_events.tsv").open("w") as g:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        steps = csv.writer(g, delimiter="\t", lineterminator="\n")
        keys = "rate version gap first label part".split()
        out.writerow(keys + ("grid threads start end edits regions associations cross releases migrated "
                             "migrated_linked replays rounds bytes max_bonds").split() + FIELDS)
        fields = "step U P Q opened closed pip2P otherP" if cycle else "step P Q second pip2P otherP"
        steps.writerow(keys + fields.split())
        gaps = ("1.005", "9") if measured else ("1.005", "1.5")
        with (root/"placements.tsv").open("w") as h:
            writer = csv.writer(h, delimiter="\t", lineterminator="\n")
            writer.writerow(["first", "label", "gap", "actual"])
            for first, label, gap in product(("syn", "alt"), ("distinct", "shared", "silent"), gaps):
                inspect_case = partial(inspect_cycle, first, {}) if cycle else partial(inspect, first)
                compare((44, gap, first, label), out, steps, setup, inspect_case)
                rows = table(root/f"{first}-{label}-{gap}"/"one/particles-0.tsv")
                actual = dist(position(rows[5], 0), position(rows[-1], 1))
                writer.writerow([first, label, gap, format(actual, ".12f")])
                f.flush()
                g.flush()
                h.flush()
