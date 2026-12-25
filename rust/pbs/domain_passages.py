"""Deterministic two-channel transfer checks for real MPI and hybrid ranks."""
import csv
import math
import shutil
import struct
import sys

from domain_assemblies import (root, fixtures, run, validate, metrics, groups,
                               table, digest, merge)


layouts = (
    ("one", "1x1x1", 1, 0, 1, None, ""),
    ("four", "2x2x1", 1, 0, 1, None, ""),
    ("stop", "1x1x2", 2, 1, 1, "four", "stop"),
    ("held", "1x1x1", 1, 1, 3, "one", "stop"),
    ("held_many", "1x1x3", 1, 1, 3, "stop", "stop"),
    ("go", "1x2x1", 2, 3, 3, "held_many", "stop+open+release"),
    ("active", "1x1x1", 1, 3, 10, "held", "stop+open+release"),
    ("advanced", "2x1x2", 1, 3, 10, "go", "stop+open+release"),
    ("tail", "1x3x1", 1, 6, 10, "advanced", "stop+open+release"),
    ("dense", "1x1x1", 1, 0, 10, None, ""),
    ("sparse", "2x1x1", 2, 0, 10, None, ""),
)
equivalent = dict(four="one", held_many="held", advanced="active")
fields = ("domains", "changes", "counts", "histogram", "observables",
          "cif", "transitions", "complexes", "transfers")


def setup(name):
    folder = root / name
    shutil.copytree(fixtures / "compartment/partners", folder)
    for f in folder.glob("*.add"):
        shutil.copy(f, f.with_suffix(".inp"))
    path = folder / "model.inp"
    path.write_text(path.read_text().replace("start parameters", """start parameters
    assocDissocWrite = true
    bondedComplexWrite = 2
    pdbWrite = 1
    transitionWrite = 1"""))
    lines = (folder / ("cross.txt" if name == "cross" else "close.txt")).read_text().splitlines()
    if name == "seam":
        for i, x, y in ((0, 8, -.502), (1, 8, .503), (3, -32, -.502), (5, -32, .503)):
            lines[i] = lines[i][:30] + f"{x:8.3f}{y:8.3f}{0:8.3f}"
    (folder / "coords").write_text("\n".join(lines) + "\n")
    return folder


def inspect(dest, t, n, edits, identities):
    folder = dest / f"restart-{t}"
    header = (folder / "manifest").read_text().splitlines()[0].split()
    version = 3 if edits else 1
    assert header[0] == "NRAM"+str(version)
    writer, step, seed, particles, ranks, *extra = map(int, header[1:])
    assert identities.setdefault(edits, writer) == writer
    assert len(set(identities.values())) == len(identities)
    assert (step, seed, particles, ranks) == (t, 123, 6, n)
    assert len(extra) == int(bool(edits))
    history = extra[0] if extra else writer
    assert history in identities.values()
    for rank in range(n):
        data = (folder / f"rank-{rank}.bin").read_bytes()
        assert data[:5] == b"NRAS" + bytes([version])
        assert struct.unpack_from("<6Q"+("Q" if extra else ""), data, 5) == (
            writer, t, 123, particles, rank, n, *extra)
    return writer, history


def events(dest, n, start, end, edits, poses):
    active = int(edits != "stop")
    expected = f"5:1:2:{active}:{active},2:4:2:{active}:{active}"
    seen = {t: {} for t in range(start, end+1)}
    for r in range(n):
        for row in table(dest / f"events-{r}.tsv"):
            t = int(row["step"])
            assert row["passages"] == expected, (dest, row)
            if row["transfers"] == "-":
                continue
            assert active and t > start
            for record in row["transfers"].split(","):
                i, before, after = map(int, record.split(":"))
                assert i not in seen[t] and i in (1, 2, 4, 5)
                assert {before, after} == ({1, 5} if i in (1, 5) else {2, 4})
                seen[t][i] = (before, after)
    frames = {}
    for row in poses:
        t, i, k, x, y, z, owner, sites = row.split("\t")
        radius = math.sqrt(sum(float(a)**2 for a in (x, y, z)))
        assert (radius <= 24 if int(k) in (0, 1, 4) else radius >= 24), (dest, row)
        assert len(sites.split("|")) == 2
        frames.setdefault(int(t), {})[int(i)] = int(k)
    state = frames[start].copy()
    assert len(state) == 6 and state[0] == 0 and state[3] == 3
    if start == 0:
        assert state == {i: i for i in range(6)}
    rows = []
    for t, changes in seen.items():
        for i, (before, after) in sorted(changes.items()):
            assert state[i] == before
            state[i] = after
            rows.append(f"{t}\t{i}\t{before}\t{after}")
        if t in frames:
            assert state == frames[t], (dest, t, state, frames[t])
    return rows


def subset(rows, pred):
    return [row for row in rows if pred(int(row.split("\t")[0]))]


def compare(name, out, stream, moves):
    folder = setup(name)
    saved, identities, offsets = {}, {}, {}
    for label, shape, threads, start, end, parent, edits in layouts:
        if label == "sparse":
            path = folder / "model.inp"
            path.write_text(path.read_text().replace("trajWrite = 1", "trajWrite = 4"))
            identities = {}
        dest, n = run(folder, start, end, label, shape, threads, parent,
                      edits.split("+") if edits else ())
        totals = metrics(dest, n, start, end, 6)
        if label == "sparse":
            result = {"domains": merge("domains", "--ranks", n, dest)[1:],
                      "changes": merge("changes", "--ranks", n, dest)}
        else:
            result = validate(dest, n, start, end)
        result["transfers"] = events(dest, n, start, end, edits, result["domains"])
        result["complexes"] = [f"{t}\t{entry}" for t in range(start+1, end+1)
                               if t % 2 == 0 or t == end for entry in groups(dest, n, t)]
        if parent:
            original = saved[parent]
            assert subset(result["domains"], lambda t: t == start) == subset(
                original["domains"], lambda t: t == start)
            assert result["transitions"][0] == original["transitions"][start-offsets[parent]]
            if end == start:
                assert not result["changes"] and totals[:7] == [0]*7
        if label in equivalent:
            target = saved[equivalent[label]]
            assert result.keys() == target.keys()
            for key, rows in result.items():
                assert rows == target[key], (name, label, key)
        if label == "tail":
            target = saved["active"]
            assert result["domains"] == subset(target["domains"], lambda t: t >= start)
            assert result["transitions"] == target["transitions"][start-3:]
            assert result["cif"] == target["cif"]
            assert result["changes"] == [row for row in target["changes"]
                                         if int(row.split(",")[0][4:]) > start]
            for key in ("transfers", "complexes"):
                assert result[key] == subset(target[key], lambda t: t > start)
        if label == "sparse":
            target = saved["dense"]
            assert result["domains"] == subset(target["domains"], lambda t: t % 4 == 0 or t == end)
            for key in ("changes", "transfers", "complexes"):
                assert result[key] == target[key], (name, label, key)
        if label == "four" and name in ("seam", "close"):
            assert totals[1] == totals[-1] == 2, (name, totals)
            if name == "seam":
                assert totals[2] == 2, (name, totals)
        if label == "active" and name in ("seam", "close"):
            assert totals[3] == 2
        if name == "cross" and label == "dense":
            assert result["transfers"]
        for t in range(min(start+1, end), end+1):
            writer, history = inspect(dest, t, n, edits, identities)
            # These cuts retain no pending encounters. Even a zero-step
            # save uses the new rates when the old history is empty.
            assert writer == history, (name, label, t, writer, history)
        saved[label], offsets[label] = result, start
        for row in result["transfers"]:
            moves.writerow([name, label, *row.split("\t")])
        out.writerow([name, label, n, threads, start, end, edits or "-", writer, history, *totals,
                      len(result["transfers"]), *(digest(result[k]) if k in result else "-" for k in fields)])
        stream.flush()


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 2:
        raise SystemExit("usage: domain_passages.py RUN")
    with (root / "domain_passages.tsv").open("w") as stream, (root / "transfers.tsv").open("w") as log:
        out = csv.writer(stream, delimiter="\t", lineterminator="\n")
        moves = csv.writer(log, delimiter="\t", lineterminator="\n")
        moves.writerow("case run step id before after".split())
        out.writerow(("case run ranks threads start end edits writer history regions associations cross "
                      "releases migrated migrated_linked replays loops bytes maxbonded moved").split()+list(fields))
        for name in ("cross", "close", "seam"):
            compare(name, out, stream, moves)
