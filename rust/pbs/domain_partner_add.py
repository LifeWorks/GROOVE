"""Check distributed release, history and ownership after two point additions."""
from collections import Counter
import csv
import math
import os
from pathlib import Path
import shutil
import struct
import subprocess
import sys

from domain_coupled import frames
from domain_states import sha, tables
from partner_add import MODES, SEEDS, prepare as model

action = os.environ["ACTION"]
shape = "sphere" if os.environ.get("SPHERE") == "1" else "box"
batch = 32
hold = "pause+first"
release = hold + "+release"
second = release + "+second"
layouts = (
    ("base", "1x1x1", 1, 1, "-", 0, 3, 0, ""),
    ("parallel", "2x1x2", 4, 1, "-", 0, 3, 2, ""),
    ("pause", "1x2x1", 2, 2, "parallel", 1, 1, 0, "pause"),
    ("first", "1x1x3", 3, 1, "pause", 1, 1, 0, hold),
    ("held", "1x1x1", 1, 1, "base", 1, 3, 0, hold),
    ("held_many", "2x2x1", 4, 1, "first", 1, 3, 2, hold),
    ("changed", "1x1x2", 2, 2, "held", 3, 3, 0, release),
    ("active", "1x1x1", 1, 1, "held", 3, 5, 0, release),
    ("active_many", "1x2x2", 4, 1, "changed", 3, 5, 2, release),
    ("second", "1x3x1", 3, 1, "active_many", 5, 5, 0, second),
    ("direct", "1x1x1", 1, 1, "active", 5, 10, 0, second),
    ("all", "2x2x1", 4, 1, "second", 5, 10, 2, second),
    ("split", "1x1x2", 2, 2, "all", 7, 10, 2, second),
    ("tail", "3x1x1", 3, 1, "split", 9, 10, 0, second),
)
equivalent = {"parallel": "base", "first": "held", "held_many": "held", "changed": "active",
              "active_many": "active", "second": "direct", "all": "direct", "split": "direct", "tail": "direct"}


def prepare(root, _):
    folder = root / "input"
    folder.mkdir()
    for name in MODES:
        stage = root / ("model-" + name)
        edits = model(stage, action, shape, "rate", name, "crowded")
        for molecule in stage.glob("*.mol"):
            shutil.copy(molecule, folder)
        text = (stage/"model.inp").read_text()
        assert text.count("restartWrite = 10") == 1
        (folder / (name + ".inp")).write_text(text.replace(
            "restartWrite = 10", "restartWrite = 1\n    assocDissocWrite = true"))
        shutil.copy(stage/"coords", folder/(name + ".txt"))
        for edit in edits:
            (folder / (name + "-" + edit + ".inp")).write_text(
                (stage/edit).read_text().replace(":14\n", f":{batch}\n"))
    for key, values in (("seeds", SEEDS), ("variants", MODES)):
        (folder/key).write_text("".join(f"{v}\n" for v in values))
    (folder/"layouts").write_text("".join(" ".join(map(str, row)).rstrip()+"\n" for row in layouts))


def decode(folder, t, n, seed, edits, frame, expected, identities, stats):
    directory = folder / f"restart-{t}"
    header, *ranks = (directory/"manifest").read_text().splitlines()
    version = 6 if "first" in edits else 5 if edits else 4 if action == "remove" else 2
    tag, ident, step, rnd, size, *extra = header.split()
    assert tag == f"NRDM{version}" and len(ranks) == n
    assert (int(step), int(rnd), int(size)) == (t, seed, n)
    assert identities.setdefault(edits, ident) == ident and len(set(identities.values())) == len(identities)
    fields = list(map(int, extra))
    starts = [2, 2+batch] if "second" in edits else [2] if "first" in edits else []
    population = [2+batch*len(starts), len(frame)] if action == "remove" else []
    assert fields[int(version >= 5):] == ([len(starts), *starts] if starts else []) + population
    unique = set()
    total = 0
    for rank in range(n):
        data = (directory / f"rank-{rank}.bin").read_bytes()
        assert data[:5] == b"NRDS" + bytes([version])
        cursor = 5

        def get(fmt):
            nonlocal cursor
            values = struct.unpack_from("<" + fmt, data, cursor)
            cursor += struct.calcsize("<" + fmt)
            return values

        assert get("5Q") == (int(ident), t, seed, n, rank)
        assert list(get("Q" * len(fields))) == fields
        cols, value = get("Qq")
        assert cols == 1
        total += value
        while cursor < len(data):
            # A removal counter does not imply a state on every point.
            tag, = get("Q")
            annotated = tag == 0
            assert annotated == (action == "change")
            members = get("Q")[0] if annotated else tag
            assert members in (1, 2)
            ids = []
            for _ in range(members):
                i, k, x, y, z = get("QQddd")
                state = get("Q")[0] if annotated else 0
                assert i not in unique and frame[i][:3] == (k, state, (x, y, z))
                unique.add(i)
                ids.append(i)
            for i in ids:
                assert frame[i][3] == (None if members == 1 else ids[1-ids.index(i)])
            for _ in range(get("Q")[0]):
                peer, gap, weight = get("Qdd")
                state = get("Q")[0] if annotated else 0
                assert members == 1 and ids[0] == 0 and peer in frame and frame[peer][1] == state
                assert gap > 0 and math.isfinite(weight) and weight > 0
                stats["history"] += 1
                stats["new_peer"] += int(peer >= 2)
        stats["shards"] += 1
        assert cursor == len(data)
    assert unique == frame.keys() and total == expected, (folder, t, total, expected)


def peer(frame):
    return frame[0][3] if 0 in frame else None


def check_path(folder, reader, seed, layout, saved, identities):
    label, _, n, _, parent, start, end, _, edits = layout
    data, digest = frames(folder, reader, n, start, end, cache=False)
    if parent != "-":
        old = saved[parent][start]
        assert all(data[start].get(i) == row for i, row in old.items()), (folder, start)
        assert (0 in old) == (0 in data[start])
    saved[label] = data
    counts, obs = (subprocess.check_output(
        [reader, cmd, *(folder/f"DATA/{name}_time_{rank}.dat" for rank in range(n))])
        for cmd, name in (("counts", "copy_numbers"), ("observables", "observables")))
    rows = tables(counts.decode())
    observations = [["Time (s)", "bound", "changed"]]
    stats = Counter()
    changes = subprocess.check_output([reader, "changes", "--ranks", str(n), folder])
    events, trace = [], []
    partners = 1 + int("first" in edits) + int("second" in edits)
    assert len(rows) == len(data) + 1
    for t, frame in data.items():
        live = int(0 in frame)
        p = peer(frame)
        state = frame[0][1] if live else 0
        k = frame[p][0] if p is not None else 0
        done = 1 - live if action == "remove" else state
        trace.append("SEFG"[k] if k else "X" if done else ".")
        assert live or action == "remove"
        assert set(frame) == set(range(1-live, 2+(partners-1)*batch))
        for i, (species, internal, xyz, linked) in frame.items():
            expected = i if i < 2 else 2 + (i-2)//batch
            assert species == expected and (i == 0 or internal == 0)
            if shape == "sphere":
                assert math.hypot(*xyz) <= 4.5+1e-12
            else:
                assert max(map(abs, xyz)) <= 3.5+1e-12
            if linked is not None:
                assert 0 in (i, linked) and frame[linked][3] == i and not done
                assert abs(math.dist(xyz, frame[linked][2]) - 1) < 1e-9
        bonds = [int(j == k) for j in range(1, partners+1)]
        free = [int(not done and not k)] + ([state] if action == "change" else [])
        free.extend((1 if j == 0 else batch) - occupied for j, occupied in enumerate(bonds))
        stamp, *cols = rows[t-start+1]
        assert abs(float(stamp)*1e6 - t) < 1e-8 and list(map(int, cols)) == free+bonds, (folder, t, cols)
        changed = live if action == "remove" else state
        if t:
            observations.append([stamp, str(sum(bonds)), str(changed)])
        if t > start:
            prev = data[t-1]
            q = peer(prev)
            assert live <= int(0 in prev)
            if q != p:
                assert p is None or q is None
                other = q if p is None else p
                partner = "SEFG"[(prev if p is None else frame)[other][0]]
                verb = "BREAK" if p is None else "BOND"
                ends = f"S,0,0,F,{other},0" if partner == "F" else f"{partner},{other},0,S,0,0"
                events.append(f"ITR:{t},{verb},{ends}")
                stats[verb] += 1
                stats["added_bonds"] += int(verb == "BOND" and other >= 2)
            if done and (0 in prev and not prev[0][1]):
                stats["events"] += 1
                stats["added_events"] += int(q is not None and q >= 2)
        if t > start or t == end:
            decode(folder, t, n, seed, edits, frame, changed, identities, stats)
    assert tables(obs.decode()) == observations, (folder, obs, observations)
    assert changes.decode().splitlines() == events, (folder, changes, events)
    return [shape, action, seed, label, n, start, end, "".join(trace),
            *(stats[key] for key in ("BOND", "BREAK", "added_bonds", "events", "added_events", "shards", "history", "new_peer")),
            digest, sha(counts), sha(obs), sha(changes)]


def check(root, reader, destination=None):
    with ((destination or root)/"added.tsv").open("w") as f:
        writer = csv.writer(f, delimiter="\t", lineterminator="\n")
        writer.writerow(("mode shape action seed case ranks start end trace bonds breaks added_bonds events "
                         "added_events shards history new_peer frames_sha256 counts_sha256 obs_sha256 changes_sha256").split())
        for mode in MODES:
            identities = {}
            for seed in SEEDS:
                saved = {}
                for layout in layouts:
                    path = root / mode / str(seed) / layout[0]
                    row = check_path(path, reader, seed, layout, saved, identities)
                    writer.writerow([mode, *row])
                    f.flush()
                for label, reference in equivalent.items():
                    assert all(saved[reference][t] == frame for t, frame in saved[label].items()), (mode, seed, label)
                print(mode, seed, "verified")


if __name__ == "__main__":
    if not __debug__ or action not in ("change", "remove"):
        raise SystemExit("require ACTION=change or remove with assertions enabled")
    {"prepare": prepare, "check": check}[sys.argv[1]](*map(Path, sys.argv[2:]))
