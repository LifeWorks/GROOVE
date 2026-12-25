"""Compare rank-local births of residents, contact pairs and their later release."""
import csv
from itertools import product
from math import dist, hypot

from compartment_contacts import release
from domain_assemblies import root, run, validate, metrics, table, digest, merge
from domain_passage_batches import types, verify
from domain_passages import setup


def calibrate(folder, seed, edits):
    run(folder, 0, 0, "probe", "1x1x1", 1, seed=seed)
    dest, _ = run(folder, 0, 0, "positions", "1x1x1", 1, "probe", edits)
    rows = sorted(table(dest/"particles-0.tsv"), key=lambda r: int(r["id"]))
    coords = folder/"coords"
    lines = coords.read_text().splitlines()
    axes = []
    for idx, row in zip((4, 2), rows[-2:]):
        p = tuple(float(row[k]) for k in "xyz")
        choices = []
        for axis, sign in product(range(3), (-1, 1)):
            q = [round(v+sign*1.008*(axis == i), 3) for i, v in enumerate(p)]
            margin = (24-hypot(*q))*(1 if idx == 4 else -1)
            if margin > 0 and max(map(abs, q)) < 47.95:
                choices.append(((q[axis] < 0) != (p[axis] < 0), margin, axis, q))
        seam, _, axis, selected = max(choices)
        if seam and axis not in axes:
            axes.append(axis)
        lines[idx] = lines[idx][:30]+"".join(f"{v:8.3f}" for v in selected)
        assert 1.007 <= dist(p, selected) <= 1.009
    coords.write_text("\n".join(lines)+"\n")
    axes += [i for i in range(3) if i not in axes]
    shape = "x".join("2" if i in axes[:2] else "1" for i in range(3))
    return merge("domains", "--ranks", 1, dest)[-2:], shape


def bonds(rows, step, jt):
    frame = [r.split("\t") for r in rows if int(r.split("\t")[0]) == step]
    paired = set()
    for row in frame:
        for i, site in enumerate(row[-1].split("|")):
            other, j = site.split(",")[-2:]
            if other != "-" and int(row[1]) < int(other):
                assert i == int(j) == 0
                paired.add((int(row[1]), int(other)))
    assert paired <= {(2, jt+1), (4, jt)}
    return int((2, jt+1) in paired), int((4, jt) in paired)


def experiment(seed, first, write, markers):
    folder = setup("cross").rename(root/f"{first}-{seed}")
    (folder/"split.inp").write_text(release())
    before = ["stop"]
    if first == "passage":
        before += ["passage", "third_stop"]
    added = before+["residents"]
    off = added+["split"]
    opened = off+["open"]
    initial, shape = calibrate(folder, seed, added)
    saved = {}
    jt = len(types(before)[1])
    steps = [
        ("base", 0, 0, "1x1x1", 1, None, []),
        ("before", 0, 0, "2x1x1", 2, "base", before),
        ("added", 0, 0, "1x3x1", 1, "before", added),
        ("one", 0, 1, "1x1x1", 1, "base", added),
        ("four", 0, 1, shape, 1, "added", added),
        ("held", 1, 3, "1x1x1", 1, "one", added),
        ("hybrid", 1, 3, "1x1x2", 2, "four", added),
        ("reset", 3, 3, "3x1x1", 1, "hybrid", off),
        ("loose", 3, 4, "1x1x1", 1, "held", off),
        ("split", 3, 4, "2x2x1", 1, "reset", off),
        ("direct", 4, 10, "1x1x1", 1, "loose", opened),
        ("advanced", 4, 10, "2x1x2", 1, "split", opened),
    ]
    for part, start, end, grid, threads, parent, edits in steps:
        path, n = run(folder, start, end, part, grid, threads, parent, edits,
                      hierarchical=part == "advanced", seed=seed)
        kinds, slots = types(edits)
        totals = metrics(path, n, start, end, len(slots))
        results = validate(path, n, start, end)
        results["transfers"] = verify(path, n, start, end, edits, results["domains"])
        frames = results["domains"]
        if start == 0 and "residents" in edits:
            assert frames[jt:jt+2] == initial
        if parent:
            prior = [r.split("\t")[1:] for r in saved[parent]["domains"] if int(r.split("\t")[0]) == start]
            assert prior == [r.split("\t")[1:] for r in frames[:len(prior)]]
        if part in ("one", "four"):
            for t in (0, 1):
                for rank in range(n):
                    for r in table(path/f"particles-{rank}.tsv"):
                        if int(r["step"]) == t and int(r["id"]) in (2, 4, jt, jt+1):
                            markers.writerow([first, seed, part, t, rank, *[r[k] for k in
                                ("id", "kind", "x", "y", "z", "complex", "sites")]])
        target = dict(four="one", hybrid="held", split="loose", advanced="direct").get(part)
        if target:
            for name, rows in results.items():
                assert rows == saved[target][name], (first, seed, part, name)
        saved[part] = results
        ct, dj = bonds(frames, end, jt)
        if end >= 4:
            assert ct == dj == 0
        write.writerow([first, seed, part, grid, threads, start, end, len(slots), ct, dj, *totals,
                        len(results["transfers"]), *(digest(results[k]) for k in fields)])


fields = "domains changes counts histogram observables cif transitions transfers".split()
if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    with (root/"batches.tsv").open("w") as f, (root/"positions.tsv").open("w") as g:
        write = csv.writer(f, delimiter="\t", lineterminator="\n")
        markers = csv.writer(g, delimiter="\t", lineterminator="\n")
        write.writerow(("first seed part grid threads start end n CT DJ regions associations cross "
                        "releases migrated migrated_linked replays rounds bytes bonds moves").split()+fields)
        markers.writerow("first seed part step rank id kind x y z complex sites".split())
        for seed, first in product((1, 7, 123), ("residents", "passage")):
            experiment(seed, first, write, markers)
            f.flush()
            g.flush()
