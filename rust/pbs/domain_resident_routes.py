"""Check distributed owner histories for added resident transfer pairs."""
import csv
from itertools import product
from math import hypot
import os
import shutil

from compartment_residents import modes, setup as resident_edits
from domain_assemblies import root, run, validate, metrics, groups, digest, table
from domain_passages import setup, subset, fields

original = "IBCODA"


def layouts(batch, cut=1, bindings=False):
    half = batch[:1]
    closed = batch+(["unbind"] if bindings else ["inactive"])
    active = closed+(["enable"] if bindings else ["active","release"])
    # One-rank uninterrupted sections and a changed-grid sequence.
    return [
        ("one", "1x1x1", 1, 0, cut, None, []),
        ("four", "2x2x1", 1, 0, cut, None, []),
        ("half", "1x1x2", 2, cut, cut, "four", half),
        ("both", "1x3x1", 1, cut, cut, "half", batch),
        ("begin", "1x1x1", 1, cut, 3, "one", batch),
        ("split", "2x2x1", 1, cut, 3, "both", batch),
        ("stop", "2x1x1", 2, 3, 3, "split", closed),
        ("quiet", "1x1x1", 1, 3, 6, "begin", closed),
        ("held_many", "1x1x3", 1, 3, 6, "stop", closed),
        ("open", "1x2x1", 2, 6, 6, "held_many", active),
        ("direct", "1x1x1", 1, 6, 10, "quiet", active),
        ("advanced", "2x1x2", 1, 6, 10, "open", active),
        ("tail", "1x3x1", 1, 8, 10, "advanced", active),
    ]


def verify(dest, ranks, start, end, kinds, pairs, active, data):
    names = {a: b for pair in pairs for a,b in (pair,pair[::-1])}
    paths = []
    enabled = set()
    for a,b in pairs:
        live = int(a in "AC" or active)
        if live:
            enabled.update((a,b))
        paths.append(f"{kinds.index(a)}:{kinds.index(b)}:2:{live}:{live}")
    moves = {t: {} for t in range(start, end+1)}
    for rank in range(ranks):
        for row in table(dest/f"events-{rank}.tsv"):
            assert row["passages"] == ",".join(paths), (dest, row["passages"], paths)
            if row["transfers"] == "-":
                continue
            t = int(row["step"])
            for entry in row["transfers"].split(","):
                idx, first, last = map(int, entry.split(":"))
                assert t > start and idx not in moves[t]
                before, after = kinds[first], kinds[last]
                assert before in enabled and names[before] == after
                assert original[idx] in (before, after)
                moves[t][idx] = before, after
    frames = {t: {} for t in moves}
    for record in data["domains"]:
        t, idx, k, x, y, z, _, _ = record.split("\t")
        tag, i = kinds[int(k)], int(idx)
        assert tag in (original[i], names.get(original[i]))
        r = hypot(float(x), float(y), float(z))
        assert r <= 24 if tag in "BDIZ" else r >= 24
        frames[int(t)][i] = tag
    previous = frames[start].copy()
    assert set(previous) == set(range(6))
    if not start:
        assert previous == dict(enumerate(original))
    history = []
    for t, changes in moves.items():
        for i, (before, after) in sorted(changes.items()):
            assert previous[i] == before
            previous[i] = after
            history.append(f"{t}\t{i}\t{before}\t{after}")
        assert previous == frames[t]
    return history


def experiment(name, mode, writer, log, seed=123):
    scene = name.split("-")[0]
    bindings = os.environ.get("RESIDENT_BINDINGS") == "1"
    initial = {"old":"close", "new":"close", "across":"seam"}.get(scene, scene)
    folder = setup(initial).rename(root/f"{name}-{mode}")
    cut = 1
    if bindings:
        from compartment_bindings import edits as binding_edits
        cut = int(scene in ("old","seam"))
        batch = binding_edits(folder, "new" if scene == "across" else scene, mode, ".inp")
        added = ["OI"] if mode == "linked" else []
    else:
        source = folder/"edits"
        batch, added = resident_edits(source, "cross", mode)
        for edit in batch+["inactive","active"]:
            shutil.copy(source/(edit+".add"), folder/(edit+".inp"))
        for k in "YZ":
            shutil.copy(source/(k+".mol"), folder)
    saved = {}
    for part, shape, workers, start, end, parent, edits in layouts(batch, cut, bindings):
        count = len(added) if len(edits) >= len(batch) else len(edits)
        extra = added[:count]
        pairs = ["AB","CD",*extra]
        kinds = original+"".join(k for k in "".join(extra) if k in "YZ")
        active = ("unbind" not in edits or "enable" in edits) if bindings else (
            "inactive" not in edits or "active" in edits)
        dest, n = run(folder, start, end, part, shape, workers, parent, edits,
                      hierarchical=part == "advanced", seed=seed)
        totals = metrics(dest, n, start, end, 6)
        data = validate(dest, n, start, end)
        data["transfers"] = verify(dest, n, start, end, kinds, pairs, active, data)
        data["complexes"] = [f"{t}\t{entry}" for t in range(start+1, end+1)
                             if t % 2 == 0 or t == end for entry in groups(dest, n, t)]
        if parent:
            assert subset(saved[parent]["domains"], lambda t: t == start) == data["domains"][:6]
            if start == end:
                assert not data["changes"] and totals[:7] == [0]*7
        baseline = {"four":"one", "split":"begin", "held_many":"quiet", "advanced":"direct"}.get(part)
        if baseline:
            for key in fields:
                assert data[key] == saved[baseline][key], (name, mode, part, key)
        if part == "tail":
            full = saved["direct"]
            assert data["domains"] == subset(full["domains"], lambda t: t >= start)
            assert data["cif"] == full["cif"]
            for key in ("counts", "observables"):
                assert data[key][0] == full[key][0] and data[key][1:] == full[key][start-5:]
            for key in ("transfers","complexes"):
                assert data[key] == subset(full[key], lambda t: t > start)
        if bindings:
            if scene in ("old", "seam") and part in ("one","four"):
                assert totals[1] == 2
            if part in ("quiet","held_many"):
                assert totals[3] == metrics_before and totals[1] == 0
            if part == "begin":
                metrics_before = totals[-1]
        elif scene != "cross":
            if part in ("one","four"):
                assert totals[1] == 2
            if part in ("direct","advanced"):
                assert totals[3] == 2
        saved[part] = data
        for row in data["transfers"]:
            log.writerow([name, mode, part, *row.split("\t")])
        writer.writerow([name, mode, part, n, workers, start, end, "+".join(edits) or "-", kinds,
                         *totals, len(data["transfers"]), *(digest(data[k]) for k in fields)])
        print(name, mode, part, len(data["transfers"]))


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    with (root/"segments.tsv").open("w") as f, (root/"transfers.tsv").open("w") as g:
        out, log = [csv.writer(h, delimiter="\t", lineterminator="\n") for h in (f, g)]
        keys = ["case", "mode", "part"]
        out.writerow(keys+("ranks threads start end edits kinds regions associations cross releases "
                           "migrated migrated_linked replays rounds bytes bonds changes_wall").split()+list(fields))
        log.writerow(keys+"step id before after".split())
        if os.environ.get("RESIDENT_BINDINGS") == "1":
            from compartment_bindings import modes as binding_modes
            cases = [(n,m,123) for n,m in product(("old","seam","new","across","cross"), binding_modes)]
        elif os.environ.get("EXTRA_RESIDENT_SEEDS") == "1":
            cases = [(f"cross-{s}", m, s)
                     for s,m in product((1, 2, 7, 17, 832), ("residents", "inside", "joint"))]
        else:
            cases = [(n,m,123) for n,m in product(("cross", "close", "seam"), modes)]
        for name, mode, seed in cases:
            experiment(name, mode, out, log, seed)
            f.flush()
            g.flush()
