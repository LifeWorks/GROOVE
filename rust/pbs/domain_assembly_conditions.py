"""Switch an auxiliary site on a bonded body, then release through a shared action."""
import csv
from itertools import product
import re

from conditional_release import setup as prepare
from domain_assemblies import root, run, validate, digest, metrics

runs = (
    ("one", "1x1x1", 1, 0, 1, None, 0, None),
    ("four", "2x2x1", 1, 0, 1, None, 0, "one"),
    ("enable", "1x2x1", 2, 1, 1, "four", 1, None),
    ("held", "1x1x1", 1, 1, 3, "one", 1, None),
    ("held_many", "1x3x1", 1, 1, 3, "enable", 1, "held"),
    ("between", "2x1x2", 1, 2, 3, "held_many", 1, "held"),
    ("release", "2x1x1", 2, 3, 3, "between", 2, None),
    ("final", "1x1x1", 1, 3, 10, "held", 2, None),
    ("final_many", "2x2x1", 1, 3, 10, "release", 2, "final"),
    ("rest", "1x1x2", 2, 4, 10, "final_many", 2, "final"),
)
fields = ("domains", "changes", "counts", "histogram", "observables", "cif", "transitions")


def setup(shape, reverse, state):
    folder = root/f"{shape}-{reverse}-{state}"
    prepare(folder, shape, 1, reverse, state, "select")
    path = folder/"model.inp"
    model = path.read_text().replace("restartWrite = 10", "restartWrite = 1")
    model = model.replace("pdbWrite = 1000000", "pdbWrite = 1\n    assocDissocWrite = true")
    model = re.sub(r"offRatekb = \S+", "offRatekb = 0", model)
    model = re.sub(r"kcat = \S+", "kcat = 1e-12", model)
    to = "P" if state == "U" else "U"
    flip = f"A(a2~{state}) -> A(a2~{to})"
    model = model.replace("end reactions", f"{flip}\n    rate = 0\n    observeLabel = gate\nend reactions")
    path.write_text(model)
    (folder/"flip.inp").write_text(f"start reactions\n{flip}\nrate = 1e10\nend reactions\n")
    pairs = [r.strip() for r in model.splitlines() if "<->" in r]
    assert len(pairs) == 4
    (folder/"release.inp").write_text("start reactions\n"+"".join(
        r+"\nkcat = 1e10\n" for r in reversed(pairs))+"end reactions\n")
    return folder


def observe(merged, first, last, initial):
    poses = {}
    for line in merged["domains"]:
        t, i, kind, _, _, _, owner, sites = line.split("\t")
        assert i == kind
        poses[int(t), i] = [s.split(",")[3:] for s in sites.split("|")]
    header, *counts = csv.reader(merged["counts"])
    assert len(header) == 11 and len(counts) == last-first+1
    titles, *labels = csv.reader(merged["observables"])
    assert titles[1:] == ["bound", "changed", "gate"]
    trace = ""
    for t, row in enumerate(counts, first):
        u, p, gu, gp, b1, b2, c1, c2, ac, ab = map(int, row[1:])
        assert u+p+ac+ab == gu+gp == b1 == c2 == b2+ab == c1+ac == 1
        assert gp == ((initial == "P") ^ (t >= 2))
        active, aux = poses[t, "0"]
        assert active == [str(p), "2" if ac else "1" if ab else "-", "0" if ac else "1" if ab else "-"]
        assert aux == [str(gp), "-", "-"]
        if t:
            values = labels[t-max(1,first)]
            assert abs(float(values[0])/3e-7-t) < 1e-6
            assert list(map(int, values[1:])) == [ac+ab, p, int(initial == "P")+int(t >= 2)]
        trace += "P" if p else "C" if ac else "B" if ab else "."
    return trace


def compare(shape, reverse, state, out, report):
    folder = setup(shape, reverse, state)
    results, traces, writers = {}, {}, {}
    for tag, grid, workers, first, last, parent, prefix, ref in runs:
        dest, n = run(folder, first, last, tag, grid, workers, parent, ("flip","release")[:prefix],
                      hierarchical=tag in ("four","between","final_many"))
        measures = metrics(dest, n, first, last, 3)
        current = validate(dest, n, first, last, "ABC")
        trace = observe(current, first, last, state)
        if parent:
            assert trace[0] == traces[parent][first]
            rows = lambda r: [s for s in r["domains"] if int(s.split("\t")[0]) == first]
            assert rows(current) == rows(results[parent])
        if first == last:
            assert not current["changes"]
        if ref and tag not in ("between","rest"):
            assert current == results[ref], (folder, tag)
        if tag in ("between","rest"):
            start = 1 if tag == "between" else 3
            assert current["domains"] == [s for s in results[ref]["domains"] if int(s.split("\t")[0]) >= first]
            assert current["changes"] == [s for s in results[ref]["changes"] if int(s.split(",")[0][4:]) > first]
            assert current["transitions"] == results[ref]["transitions"][first-start:]
            assert current["cif"] == results[ref]["cif"]
            for field in ("counts","observables"):
                assert current[field][1:] == results[ref][field][first-start+1:]
        for t in range(min(first+1,last), last+1):
            version, *meta = (dest/f"restart-{t}/manifest").read_text().splitlines()[0].split()
            assert version == ("NRAM3" if prefix else "NRAM2")
            assert writers.setdefault(prefix, meta[0]) == meta[0] and len(set(writers.values())) == len(writers)
            assert list(map(int, meta[1:5])) == [t,123,3,n]
            if prefix:
                assert meta[5] in writers.values() and (t == first or meta[5] == meta[0])
        results[tag] = current
        traces[tag] = dict(enumerate(trace, first))
        out.writerow([folder.name, tag, n, workers, first, last, prefix, trace, *measures,
                      *(digest(current[k]) for k in fields)])
        report.flush()
    original = traces["one"][1]
    assert original in (".", "B" if state == "U" else "C")
    if original != ".":
        assert all(traces["held"][t] == original for t in (1,2,3))
        assert all(traces["final"][t] == "P" for t in range(4,11))
    return original


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    with (root/"conditional_domains.tsv").open("w") as f:
        writer = csv.writer(f, delimiter="\t", lineterminator="\n")
        writer.writerow(("case run ranks threads start end prefix trace regions associations cross releases "
                         "migrated migrated_linked replays rounds bytes max_bonds").split()+list(fields))
        bound = [compare(*params, writer, f) for params in product(("box","sphere","wall"), (0,1), "UP")]
        assert set(bound) >= {"B","C"}
        print("Bound switches followed by release", bound.count("B"), bound.count("C"))
