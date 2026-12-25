"""Direct and staged NRAM4 resumes with competing changes in source, sink and pair rates."""
import csv
import math
import re

import domain_assembly_turnover as base

modes = ("replace", "state", "shared")
edits = ("hold", "fast", "stop", "restore")
# on, off, source mean, sink rate, switch rate
rates = [(100, 0, 0, 0, 0), (1e7, 1e9, 4.25, 3e6, 1e12),
         (0, 0, 0, 1e12, 0), (1e7, 1e9, 1.25, 0, 1e12)]
# name, grid, workers, start, end, parent, prefix length, equivalent run
runs = (
    ("one", "1x1x1", 1, 0, 1, None, 0, None),
    ("four", "2x2x1", 1, 0, 1, None, 0, "one"),
    ("now", "1x2x1", 2, 1, 1, "four", 1, None),
    ("immediate", "1x1x3", 1, 1, 1, "now", 2, None),
    ("direct", "1x1x1", 1, 1, 5, "one", 2, None),
    ("staged", "2x1x2", 1, 1, 5, "immediate", 2, "direct"),
    ("hold", "1x1x1", 1, 1, 4, "one", 1, None),
    ("held_many", "1x1x2", 2, 1, 4, "now", 1, "hold"),
    ("go", "1x3x1", 1, 4, 4, "held_many", 2, None),
    ("active", "1x1x1", 1, 4, 7, "hold", 2, None),
    ("advanced", "2x2x1", 1, 4, 7, "go", 2, "active"),
    ("off", "1x1x2", 2, 7, 7, "advanced", 3, None),
    ("paused", "1x1x1", 1, 7, 10, "active", 3, None),
    ("cold", "1x3x1", 1, 7, 10, "off", 3, "paused"),
    ("again", "1x1x3", 1, 7, 7, "off", 4, None),
    ("final", "1x1x1", 1, 7, 10, "active", 4, None),
    ("final_many", "2x1x2", 1, 7, 10, "again", 4, "final"),
    ("tail", "1x2x1", 2, 9, 10, "final_many", 4, None),
)


def setup(mode, sphere):
    folder, labels = base.setup(mode, sphere)
    path = folder/"model.inp"
    text = path.read_text().replace("trajWrite = 2", "trajWrite = 1")
    text = text.replace("offRatekb = 1000000000.0", "offRatekb = 0")
    if mode == "shared":
        text = text.replace("onRate3Dka = 10000000.0", "onRate3Dka = 1")
    volume = 4*math.pi*15**3/3 if sphere else 24**3
    lines = [row.strip() for row in text.splitlines() if "->" in row]
    assert len(lines) == (3 if mode == "replace" else 4)
    text = re.sub(r"(?m)^(\s*rate = )\S+", r"\g<1>0", text)
    if mode == "replace":
        text = text.replace(lines[-1]+"\n    rate = 0", lines[-1]+"\n    rate = 1e12")
    path.write_text(text)
    for edit, (on, off, mean, sink, switch) in zip(edits, rates):
        applied = ["start reactions"]
        for rule in reversed(lines):
            applied.append(rule)
            if "<->" in rule:
                applied.extend([f"onRate3Dka = {on}", f"offRatekb = {off}"])
            else:
                value = (mean/(0.6022*volume*3e-7) if rule.startswith("0 ->")
                         else sink if rule.endswith("-> 0") else switch)
                applied.append(f"rate = {value}")
        (folder/(edit+".inp")).write_text("\n".join(applied+["end reactions", ""]))
    return folder, labels


def segment(data, t):
    return [row for row in data["domains"] if int(row.split("\t")[0]) == t]


def compare(mode, sphere, out, detail, report, history):
    folder, labels = setup(mode, sphere)
    initial = {name: int(name in ("added", "lost"))*2 for name in set(labels.values())-{"bound"}}
    start = (({0: 0, 1: 0}, set(), 2, 0, initial), 0, "")
    results, saved, writers = {}, {}, {}
    for tag, grid, workers, first, last, parent, length, ref in runs:
        dest, n = base.run(folder, first, last, tag, grid, workers, parent, edits[:length],
                           hierarchical=tag in ("staged", "cold", "final_many"))
        previous = saved[parent][first] if parent else start
        trace = {first:previous}
        updated = rates[length-1][2:4] if length else (0, 1e12 if mode == "replace" else 0)
        merged, frames = base.physical(mode, labels, dest, n, first, last, trace, detail,
                                       rates=updated, prior=writers.values(), period=1)
        if parent:
            assert segment(merged, first) == segment(results[parent], first), (folder, tag, "poses")
        if first == last:
            assert not merged["changes"]
            if length >= 3:
                assert trace[first][1] == 0
            else:
                assert trace[first] == previous, (folder, tag, "history")
        if ref:
            assert merged == results[ref], (folder, tag, ref, "output")
            assert all(trace[t] == saved[ref][t] for t in range(first+1, last+1)), (folder, tag, ref)
        if tag == "tail":
            assert all(trace[t] == saved["final"][t] for t in range(first, last+1))
            assert merged["cif"] == results["final"]["cif"]
            assert merged["transitions"] == results["final"]["transitions"][-2:]
        for t in range(min(first+1, last), last+1):
            path = dest/f"restart-{t}/manifest"
            writer, step, seed, allocated, ranks, prior, live = map(int, path.read_text().splitlines()[0].split()[1:])
            assert writers.setdefault(length, writer) == writer
            assert len(set(writers.values())) == len(writers)
            record, kept, checksum = trace[t]
            if t > first or not kept:
                assert prior == writer
            if tag in ("now", "immediate") and mode == "shared":
                assert kept > 0 and prior == writers[0]
            if length == 0:
                assert allocated == 2 and live == (0 if mode == "replace" else 2)
                if mode == "state":
                    assert record[3] == 1
            if length == 1:
                assert allocated == 2 and not any(record[0].values())
                if mode == "state":
                    assert record[3] == 1
            if length == 2 and t > first:
                assert allocated > 2
                if mode in base.stateful:
                    # A release consumes that member's switch visit.
                    released = {int(parts[k]) for parts in csv.reader(merged["changes"])
                                if parts[:2] == [f"ITR:{t}", "BREAK"] for k in (3, 6)}
                    old = trace[t-1][0][0]
                    assert all(state == (old[i] if i in released else 1)
                               for i, state in record[0].items())
            if length == 3:
                assert kept == 0 and allocated == previous[0][2]
                if t > first:
                    assert set(record[0]) == record[1]
        if tag in ("paused", "cold"):
            assert not merged["changes"]
        if mode == "state" and tag in ("direct", "active"):
            assert any(",BREAK," in row for row in merged["changes"])
        results[tag] = merged
        saved[tag] = trace
        out.writerow([folder.name, tag, n, workers, first, last, length, ref or "-", writer, prior,
                      allocated, live, kept, *(base.digest(merged[k]) for k in base.outputs)])
        report.flush()
        history.flush()


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    with (base.root/"combined.tsv").open("w") as report, (base.root/"combined_components.tsv").open("w") as history:
        out = csv.writer(report, delimiter="\t", lineterminator="\n")
        detail = csv.writer(history, delimiter="\t", lineterminator="\n")
        out.writerow(("case run ranks threads start end prefix reference writer history allocated live "
                      "retained").split()+list(base.outputs))
        detail.writerow(("case run step writer allocated live created removed bonds bound "
                         "active retained components").split())
        for sphere in (False, True):
            for mode in modes:
                compare(mode, sphere, out, detail, report, history)
    print(len(modes)*len(runs)*2, "matched turnover and rate segments")
