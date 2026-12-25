"""Change the number of plane catalysts at a spatial checkpoint."""
import csv
from itertools import product

from domain_assemblies import root, run, metrics, validate, groups, digest, table
from domain_plane import FIELDS, configure, inspect, at_or_after
from plane_add import setup, stop


def segments(edits):
    yield "one", "1x1x1", 1, 0, 1, None, []
    yield "four", "2x2x1", 1, 0, 1, None, []
    yield "hold", "1x1x2", 2, 1, 1, "four", edits[:1]
    previous = "hold"
    for n in range(2, len(edits)):
        grid = "1x3x1" if n == 2 else "2x1x1"
        yield edits[n-1], grid, 1, 1, 1, previous, edits[:n]
        previous = edits[n-1]
    yield "ready", "1x2x1", 2, 1, 1, previous, edits
    yield "full", "1x1x1", 1, 1, 10, "one", edits
    yield "advanced", "2x1x2", 1, 1, 10, "ready", edits
    yield "tail", "1x3x1", 1, 5, 10, "advanced", edits
    yield "held", "1x1x1", 1, 1, 3, "one", edits[:1]
    yield "held_many", "2x2x1", 1, 1, 3, "hold", edits[:1]
    yield "insert", "1x1x2", 2, 3, 3, "held_many", edits[:-1]
    yield "late", "1x1x1", 1, 3, 10, "held", edits
    yield "delayed", "1x2x2", 1, 3, 10, "insert", edits


def frame(data, step):
    return [r for r in data["domains"] if int(r.split("\t")[0]) == step]


def compare(case, batch, label, out, trace):
    folder = root / "-".join((case, batch, label))
    _, edits = setup(folder, case, "123", batch, label)
    _, initial, floor = configure(folder, 19, edits)
    assert initial == 4
    saved = {}
    matches = {"four": "one", "held_many": "held", "advanced": "full", "delayed": "late"}
    for part, grid, threads, start, end, parent, changes in segments(edits):
        count = initial
        if len(changes) > 1:
            count = 5 if batch == "split" and len(changes) == 2 else 6
        dest, ranks = run(folder, start, end, part, grid, threads, parent, changes,
                          hierarchical=part in ("advanced", "delayed"))
        totals = metrics(dest, ranks, start, end, count)
        empty = sum(int(r["particles"]) == 0 for rank in range(ranks)
                    for r in table(dest / f"events-{rank}.tsv"))
        data = validate(dest, ranks, start, end)
        data["complexes"] = [f"{t}\t{entry}" for t in range(start+1, end+1)
                             for entry in groups(dest, ranks, t)]
        state = inspect(data, 19, case, label, floor, start, end)
        labels = list(csv.DictReader(data["observables"]))
        observations = {row[0]: {k: int(v) for k, v in values.items() if k != "Time (s)"}
                        for row, values in zip((r for r in state if r[0]), labels)}
        for values in observations.values():
            if label == "distinct":
                assert ("altP" in values) == (count >= 5)
                assert ("thirdP" in values) == (count == 6)
        if parent:
            prior, prev = saved[parent]
            old = frame(prior, start)
            assert frame(data, start)[:len(old)] == old
            assert all(observations[start][k] == v for k, v in prev[start].items())
            assert all(v == 0 for k, v in observations[start].items() if k not in prev[start])
            if start == end:
                assert not data["changes"] and totals[:7] == [0]*7
        if part in matches:
            reference = saved[matches[part]][0]
            for name in FIELDS:
                assert data[name] == reference[name], (folder, part, name)
        if part == "tail":
            full = saved["full"][0]
            assert data["domains"] == at_or_after(full["domains"], start)
            assert data["cif"] == full["cif"]
            assert data["complexes"] == at_or_after(full["complexes"], start+1)
            for name in ("counts", "observables"):
                assert data[name][0] == full[name][0] and data[name][1:] == full[name][start:]
            assert data["transitions"] == full["transitions"][start-1:]
            assert data["changes"] == [r for r in full["changes"] if int(r.split(",")[0][4:]) > start]
        saved[part] = data, observations
        key = (stop, case, batch, label, part)
        for row in state:
            names = observations.get(row[0], {})
            trace.writerow([*key, *row, *(names.get(k, "-") for k in ("pip2P", "altP", "thirdP"))])
        out.writerow([*key, grid, threads, start, end, count, empty, "+".join(changes) or "-",
                      *totals, *(digest(data[name]) for name in FIELDS)])


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    with (root/"domain_plane_add.tsv").open("w") as f, (root/"plane_add_events.tsv").open("w") as g:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        trace = csv.writer(g, delimiter="\t", lineterminator="\n")
        keys = "edit case batch label part".split()
        out.writerow(keys + ("grid threads start end population empty edits regions associations cross releases "
                             "migrated migrated_linked replays rounds bytes max_bonds").split() + FIELDS)
        trace.writerow(keys + "step converted anchored bonds adapter pip2P altP thirdP".split())
        for params in product(("switch", "plane", "survive", "side", "release"),
                              ("together", "split"), ("distinct", "shared", "silent")):
            compare(*params, out, trace)
            f.flush()
            g.flush()
