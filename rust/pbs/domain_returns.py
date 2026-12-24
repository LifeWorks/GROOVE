"""Independent point changes and immediate binding across owner changes."""
from collections import Counter
import csv
from itertools import product
import math
import os
from pathlib import Path
import shutil
import struct
import subprocess
import sys

from domain_coupled import frames, release_draw
from domain_states import sha, stream, tables
from independent_return import build

shape = "sphere" if os.environ.get("SPHERE") == "1" else "box"
modes = ("coupled", "labeled", "unlabeled")
orders = ("ECFR", "RECF", "CFRE")
seeds = (1, 17, 832, 123)
cases = {mode+"_"+order: (mode, order) for mode, order in product(modes, orders)}
rates = {"": (2e5, 5e5), "hold": (0., 0.), "force": (1e10, 1e10), "back": (2e5, 5e5)}
layouts = (
    ("one", "1x1x1", 1, 1, "-", 0, 10, 0, ""),
    ("multi", "2x2x1", 4, 1, "-", 0, 10, 2, ""),
    ("hybrid", "1x1x2", 2, 2, "multi", 3, 10, 2, ""),
    ("now", "2x1x1", 2, 2, "multi", 1, 1, 0, "hold"),
    ("held", "1x1x1", 1, 1, "one", 1, 4, 0, "hold"),
    ("paused", "1x1x3", 3, 1, "now", 1, 4, 3, "hold"),
    ("direct", "1x1x1", 1, 1, "held", 4, 10, 0, "hold+force"),
    ("forced", "1x2x2", 4, 1, "paused", 4, 10, 2, "hold+force"),
    ("edit", "1x2x1", 2, 2, "forced", 7, 7, 0, "hold+force+back"),
    ("reset", "1x1x1", 1, 1, "direct", 7, 10, 0, "hold+force+back"),
    ("last", "2x1x2", 4, 1, "edit", 7, 10, 2, "hold+force+back"),
)
peers = {"multi": "one", "hybrid": "one", "paused": "held", "forced": "direct", "last": "reset"}


def prepare(root, _):
    folder = root / "input"
    folder.mkdir()
    for name, (mode, order) in cases.items():
        stage = root / ("model-" + name)
        build(stage, shape, mode, order, "both")
        for mol in stage.glob("*.mol"):
            shutil.copy(mol, folder)
        text = (stage / "model.inp").read_text()
        assert text.count("restartWrite = 10") == 1
        text = text.replace("restartWrite = 10", "restartWrite = 1\n    assocDissocWrite = true")
        # The same independent return can bind either partner at step one.
        # Keep the ordinary U start as well.
        if order == "RECF":
            text = text.replace("S : 1 (ser~U)", "S : 1 (ser~P)")
        (folder / (name + ".inp")).write_text(text)
        shutil.copy(stage / "coords", folder / (name + ".txt"))
        for key, (up, down) in rates.items():
            if key:
                (folder / f"{name}-{key}.inp").write_text(
                    f"start reactions\nS(ser~P) -> S(ser~U)\nrate={down}\n"
                    f"S(ser~U) -> S(ser~P)\nrate={up}\nend reactions\n")
    for key, values in (("variants", cases), ("seeds", seeds)):
        (folder / key).write_text("".join(f"{v}\n" for v in values))
    (folder / "layouts").write_text("".join(" ".join(map(str, row)).rstrip()+"\n" for row in layouts))


def shards(folder, n, seed, t, edits, identities, totals):
    directory = folder / f"restart-{t}"
    head, *ranks = (directory / "manifest").read_text().splitlines()
    version = 5 if edits else 2
    tag, *values = head.split()
    fields = tuple(map(int, values))
    ident, step, rnd, count = fields[:4]
    assert tag == f"NRDM{version}" and (step, rnd, count, len(ranks)) == (t, seed, n, n)
    assert identities.setdefault(edits, ident) == ident and len(set(identities.values())) == len(identities)
    assert len(fields) == (5 if edits else 4)
    counters = [0, 0]
    for rank in range(n):
        data = (directory / f"rank-{rank}.bin").read_bytes()
        assert data[:5] == b"NRDS"+bytes([version])
        schema = "<5Q" + ("Q" if edits else "") + "Qqq"
        *fixed, labels, changed, returned = struct.unpack_from(schema, data, 5)
        assert fixed == [ident, t, seed, n, rank, *fields[4:]] and labels == 2
        counters[0] += changed
        counters[1] += returned
    assert counters == list(totals), (folder, t, counters, totals)


def inspect(path, reader, variant, seed, layout, saved, identities):
    mode, order = cases[variant]
    label, _, n, _, parent, start, end, _, edits = layout
    data, digest = frames(path, reader, n, start, end, cache=False)
    if parent == "-":
        changed, returned = 0, 1
        assert data[0][0][1] == int(order == "RECF") and data[0][0][3] is None
    else:
        before, history = saved[parent]
        assert data[start] == before[start]
        changed, returned = history[start]
    counts, obs = (subprocess.check_output(
        [reader, cmd, *(path/f"DATA/{name}_time_{rank}.dat" for rank in range(n))])
        for cmd, name in (("counts", "copy_numbers"), ("observables", "observables")))
    rows = tables(counts.decode())
    products = {"E": "E(kin!1).S(ser~U!1)", "F": "S(ser~U!1).F(kin!1)"}
    assert rows[0] == ["Time (s)", "S(ser~U)", "S(ser~P)", "E(kin)", "F(kin)",
                       *(products[k] for k in order if k in products)], (path, rows[0])
    assert len(rows) == len(data)+1
    expected = [["Time (s)", "bound", "changed", "returned"]]
    events, trace, history = [], [], {}
    stats = Counter()
    active = rates[edits.split("+")[-1]]
    for t, frame in data.items():
        assert set(frame) == {0, 1, 2}
        _, state, pos, p = frame[0]
        assert state in (0, 1) and (not state or p is None)
        assert p in (None, 1, 2)
        trace.append("P" if state else "." if p is None else "SEF"[p])
        for i, (kind, bit, xyz, peer) in frame.items():
            assert kind == i and (i == 0 or (bit == 0 and peer == (0 if p == i else None)))
            assert math.hypot(*xyz) <= 100+1e-10 if shape == "sphere" else max(map(abs, xyz)) <= 72.11+1e-10
            if i and not state:
                if p == i:
                    assert abs(math.dist(pos, xyz)-1) < 1e-9
                elif p is None:
                    assert math.dist(pos, xyz) >= 1-1e-10
        if t > start:
            prev = data[t-1]
            _, old, origin, q = prev[0]
            if q is None:
                chosen = next(stream(seed, t, 0, 3)) < -math.expm1(-active[old]*1e-6)
                trial = old ^ int(chosen)
                if state != trial:
                    assert chosen and old == state == 1 and p is None and pos == origin
                    stats["reverted"] += 1
                if chosen and p is None:
                    assert pos == origin
                if old and not state and p is not None:
                    stats["immediate"] += 1
                    partner = prev[p][2]
                    assert math.dist(origin, partner) >= 1-1e-10
                    for x, y, u, v in zip(pos, frame[p][2], origin, partner):
                        assert abs(x+y-u-v) < 1e-9
            else:
                assert p is None and pos == origin
                chance = (0.7 if q == 1 else 0.2) if mode == "coupled" else 0.
                assert state == int(release_draw(seed, t, 0, q) < chance)
                stats["coupled"] += state
            if state != old:
                changed += state
                returned += 1-state
                stats["changed" if state else "returned"] += 1
            if p != q:
                assert p is None or q is None
                other = p or q
                verb = "BOND" if p else "BREAK"
                ends = "E,1,0,S,0,0" if other == 1 else "S,0,0,F,2,0"
                events.append(f"ITR:{t},{verb},{ends}")
                stats[verb] += 1
                stats["SEF"[other]] += int(verb == "BOND")
        history[t] = (changed, returned)
        stamp, *values = rows[t-start+1]
        assert abs(float(stamp)*1e6-t) < 1e-8
        occupied = {"E": p == 1, "F": p == 2}
        assert list(map(int, values)) == [p is None and not state, state, p != 1, p != 2,
                                          *(occupied[k] for k in order if k in occupied)]
        if t:
            expected.append([stamp, str(int(p is not None)), str(changed), str(returned)])
        if t > start or t == end:
            shards(path, n, seed, t, edits, identities, history[t])
            stats["shards"] += n
    assert tables(obs.decode()) == expected, (path, obs, expected)
    raw = subprocess.check_output([reader, "changes", "--ranks", str(n), path])
    assert raw.decode().splitlines() == events
    saved[label] = data, history
    if label in peers:
        for left, right in zip(saved[label], saved[peers[label]]):
            assert all(right[t] == row for t, row in left.items()), (variant, seed, label)
    return [shape, mode, order, seed, label, n, start, end, "".join(trace),
            *(stats[k] for k in ("BOND", "BREAK", "E", "F", "changed", "coupled", "returned",
                                 "immediate", "reverted", "shards")),
            digest, sha(counts), sha(obs), sha(raw)]


def check(root, reader):
    rows = []
    with (root / "independent.tsv").open("w") as file:
        out = csv.writer(file, delimiter="\t", lineterminator="\n")
        out.writerow(("shape mode order seed case ranks first last trace bonds breaks E F changed "
                      "coupled returned immediate reverted shards frames_sha256 counts_sha256 "
                      "observations_sha256 changes_sha256").split())
        for name in cases:
            identities = {}
            for seed in seeds:
                saved = {}
                for layout in layouts:
                    row = inspect(root/name/str(seed)/layout[0], reader, name, seed, layout, saved, identities)
                    out.writerow(row)
                    rows.append(row)
                file.flush()
            print(name, "ok", flush=True)
    assert len(rows) == len(cases)*len(seeds)*len(layouts)
    for mode in modes:
        control = [r for r in rows if r[1] == mode and r[4] == "one"]
        assert all(sum(r[k] for r in control) > 0 for k in (9, 10, 11, 12, 13, 15, 16))
        assert (sum(r[14] for r in control) > 0) == (mode == "coupled")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    {"prepare": prepare, "check": check}[sys.argv[1]](*map(Path, sys.argv[2:]))
