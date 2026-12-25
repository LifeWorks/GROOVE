"""Preserve the compartment side and ID of every old and new local particle."""
import csv
import math
import os
from itertools import product
from domain_assemblies import root, run, validate, metrics, groups, digest, table
from domain_passages import setup, subset, fields


mixed = os.environ.get("PASSAGE_MIXED") == "1"
inside, outside = (24, 128) if mixed else (2, 0)


def layouts(first, second):
    half = "stop+"+first
    both = half+"+"+second
    opened = both+"+open"
    closed = opened+"+third_stop+release"
    return [
        ("one", "1x1x1", 1, 0, 1, None, ""),
        ("four", "2x2x1", 1, 0, 1, None, ""),
        ("stop", "1x1x2", 2, 1, 1, "four", "stop"),
        ("half", "1x3x1", 1, 1, 1, "stop", half),
        ("both", "2x1x1", 2, 1, 1, "half", both),
        ("open", "1x1x2", 2, 1, 1, "both", opened),
        ("full", "1x1x1", 1, 1, 3, "one", opened),
        ("split", "2x2x1", 1, 1, 3, "open", opened),
        ("pause", "2x1x1", 2, 3, 3, "split", closed),
        ("direct", "1x1x1", 1, 3, 10, "full", closed),
        ("advanced", "2x1x2", 1, 3, 10, "pause", closed),
        ("tail", "1x3x1", 1, 6, 10, "advanced", closed),
    ]


def types(edits):
    kinds = slots = "IBCODA"
    for edit in edits:
        if edit == "residents":
            kinds += "JT"
            slots += "JT"
        elif edit == "passage":
            kinds += "FE"
            slots += "F"*inside+"E"*outside
    return kinds, slots


def verify(dest, n, start, end, edits, domains):
    kinds, slots = types(edits)
    pairs = [("A", "B"), ("C", "D")]
    if "passage" in edits:
        pairs.append(("E", "F"))
    awake = {a: ("third_stop" not in edits if a == "E" else not edits or "open" in edits)
             for a, b in pairs}
    paths = ",".join(f"{kinds.index(a)}:{kinds.index(b)}:2:{int(awake[a])}:{int(awake[a])}"
                     for a, b in pairs)
    moves = {t: {} for t in range(start, end+1)}
    for rank in range(n):
        for row in table(dest/f"events-{rank}.tsv"):
            t = int(row["step"])
            assert row["passages"] == paths, (dest, paths, row)
            if row["transfers"] == "-":
                continue
            for entry in row["transfers"].split(","):
                idx, prev, now = map(int, entry.split(":"))
                assert idx not in moves[t] and t > start
                pair, = [a for a, b in pairs if {kinds[prev], kinds[now]} == {a, b} and slots[idx] in (a, b)]
                assert awake[pair]
                moves[t][idx] = (kinds[prev], kinds[now])
    frames = {t: {} for t in moves}
    for record in domains:
        step, idx, kind, x, y, z, owner, sites = record.split("\t")
        tag = kinds[int(kind)]
        r = math.hypot(float(x), float(y), float(z))
        assert r <= 24 if tag in "BDFIJ" else r >= 24
        frames[int(step)][int(idx)] = tag
    previous = frames[start].copy()
    assert set(previous) == set(range(len(slots)))
    for i, label in previous.items():
        assert slots[i] == label or any({slots[i], label} == set(pair) for pair in pairs)
    if start == 0:
        assert previous == dict(enumerate(slots))
    if start == 1:
        assert all(previous[i] == slots[i] for i in range(6, len(slots)))
    history = []
    for step, updates in moves.items():
        for idx, (prior, new) in sorted(updates.items()):
            assert previous[idx] == prior
            previous[idx] = new
            history.append(f"{step}\t{idx}\t{prior}\t{new}")
        assert previous == frames[step]
    return history


def experiment(name, first, out, log):
    second = "residents" if first == "passage" else "passage"
    folder = setup(name).rename(root/f"{name}-{first}")
    if mixed:
        path = folder/"passage.inp"
        text = path.read_text()
        assert text.count("F : 2") == text.count("E : 0") == 1
        path.write_text(text.replace("F : 2", f"F : {inside}").replace("E : 0", f"E : {outside}"))
    saved = {}
    for part, shape, threads, start, end, parent, updates in layouts(first, second):
        edits = updates.split("+") if updates else []
        kinds, slots = types(edits)
        dest, n = run(folder, start, end, part, shape, threads, parent, edits, hierarchical=part == "advanced")
        totals = metrics(dest, n, start, end, len(slots))
        data = validate(dest, n, start, end)
        data["transfers"] = verify(dest, n, start, end, edits, data["domains"])
        data["complexes"] = [f"{t}\t{entry}" for t in range(start+1, end+1)
                             if t % 2 == 0 or t == end for entry in groups(dest, n, t)]
        if parent:
            prior = subset(saved[parent]["domains"], lambda t: t == start)
            changed = subset(data["domains"], lambda t: t == start)
            assert prior == changed[:len(prior)] and len(changed) == len(slots)
            if start == end:
                assert not data["changes"] and totals[:7] == [0]*7
        target = {"four": "one", "split": "full", "advanced": "direct"}.get(part)
        if target:
            for k in data:
                assert data[k] == saved[target][k], (name, first, part, k)
        if part == "tail":
            full = saved["direct"]
            assert data["domains"] == subset(full["domains"], lambda t: t >= start)
            assert data["cif"] == full["cif"] and data["transitions"] == full["transitions"][start-3:]
            for k in ("counts", "observables"):
                assert data[k][0] == full[k][0] and data[k][1:] == full[k][start-2:]
            for k in ("transfers", "complexes"):
                assert data[k] == subset(full[k], lambda t: t > start)
            assert data["changes"] == [r for r in full["changes"] if int(r.split(",")[0][4:]) > start]
        if name != "cross" and part in ("four", "one"):
            assert totals[1] == 2
        if name != "cross" and part in ("direct", "advanced"):
            assert totals[3] == 2
        saved[part] = data
        for row in data["transfers"]:
            log.writerow([name, first, part, *row.split("\t")])
        out.writerow([name, first, part, n, threads, start, end, updates or "-", kinds, slots,
                      *totals, len(data["transfers"]), *(digest(data[k]) for k in fields)])


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    with (root/"passage_batches.tsv").open("w") as f, (root/"transfers.tsv").open("w") as g:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        log = csv.writer(g, delimiter="\t", lineterminator="\n")
        keys = ["case", "first", "part"]
        out.writerow(keys+("ranks threads start end edits kinds slots regions associations cross releases "
                           "migrated migrated_linked replays rounds bytes bonds changes_wall").split()+list(fields))
        log.writerow(keys+"step id before after".split())
        for name, first in product(("cross", "seam", "close"), ("residents", "passage")):
            experiment(name, first, out, log)
            f.flush()
            g.flush()
