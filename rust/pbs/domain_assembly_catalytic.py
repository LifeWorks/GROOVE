"""Test release-coupled switching in the presence of independent births and sinks."""
import csv
from itertools import product

from domain_assembly_turnover import setup, physical, run, interval, digest, outputs, root

schedules = {
    "ordinary": ("1e9","1e-12","0"),
    "catalytic": ("0","1e9","0"),
    "mixed": ("4e8","6e8","1e6"),
}
layouts = (
    ("one", "1x1x1", 1, 0, 10, None, False),
    ("four", "2x2x1", 1, 0, 10, None, True),
    ("split", "2x1x2", 1, 0, 1, None, False),
    ("still", "1x2x1", 2, 1, 1, "split", False),
    ("thirds", "1x1x3", 1, 1, 7, "still", True),
    ("rest", "2x1x1", 2, 7, 10, "thirds", False),
)


def encode(items):
    return ",".join(map(str,sorted(items))) or "-"


def decisions(folder, width, index, schedule, full, checkpoints, out):
    transitions = {t: [] for t in range(11)}
    for row in csv.reader(full["changes"]):
        step, event, kind, first, a, other, second, b = row
        assert kind == other == "A" and a == "0" and b == "1"
        transitions[int(step[4:])].append((event, int(first), int(second)))
    edges = set()
    names, *counts = csv.reader(full["counts"])
    assert len(counts) == 11 and len(names) == 2+2*width
    for t, row in enumerate(counts):
        states, bound, _, n, _ = checkpoints[t][0]
        old = checkpoints[max(0,t-1)][0][0]
        created = set(states)-set(old)
        removed = set(old)-set(states)
        changed = {i for i in set(states)&set(old) if states[i] != old[i]}
        assert all(states[i] == 0 for i in created)
        assert all(old[i] == 1 for i in removed)
        released, associated = set(), set()
        for event, i, j in transitions[t]:
            edge = (i,j)
            if event == "BREAK":
                edges.remove(edge)
                released.add(edge[index])
            else:
                assert event == "BOND" and edge not in edges
                edges.add(edge)
                associated.add(edge[index])
        assert n == len(edges)
        assert bound == {i for pair in edges for i in pair}
        assert all(states[pair[index]] == 0 for pair in edges)
        if schedule == "ordinary":
            assert not changed and not removed
        if schedule == "catalytic":
            assert changed == released, (folder, t, changed, released)
        expected = []
        for site in range(width):
            p = sum(states.values()) if site == index else 0
            expected.extend((len(states)-p-(n if site < 2 else 0),p))
        assert list(map(int,row[1:])) == expected+[n]
        out.writerow([folder.name, t, len(states), n, *(encode(s) for s in
                      (created, removed, associated, released, changed, {i for i,v in states.items() if v}))])
    if schedule != "mixed":
        assert checkpoints[1][0][3] == 1, folder


def compare(sphere, width, site, schedule, out, detail, events):
    mode = "shared" if width == 7 else "state"
    index = "cq".index(site)
    case = f"{schedule}_{site}_{width}"
    folder, labels = setup(mode, sphere, width=width, case=case, release=(site,*schedules[schedule]))
    path = folder/"model.inp"
    sparse = path.read_text()
    initial = {name: int(name in ("added","lost"))*2 for name in set(labels.values())-{"bound"}}
    checkpoints = {0: (({0: 0, 1: 0}, set(), 2, 0, initial), 0, "")}
    for label, grid, workers, start, end, parent, hierarchical in layouts:
        path.write_text(sparse.replace("trajWrite = 2", "trajWrite = 1") if label == "one" else sparse)
        dest, n = run(folder, start, end, label, grid, workers, parent, hierarchical=hierarchical)
        merged, frames = physical(mode, labels, dest, n, start, end, checkpoints, detail,
                                  width=width, active=index, newborn=0)
        if label == "one":
            full = merged
            decisions(folder, width, index, schedule, full, checkpoints, events)
        else:
            expected = interval(full, folder, start, end, frames)
            for key in outputs:
                assert merged[key] == expected[key], (folder.name, label, key)
        out.writerow([folder.name, label, n, workers, start, end, *(digest(merged[k]) for k in outputs)])


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    with (root/"catalytic_population.tsv").open("w") as result, \
         (root/"catalytic_components.tsv").open("w") as history, \
         (root/"catalytic_decisions.tsv").open("w") as actions:
        out, detail, events = [csv.writer(f, delimiter="\t", lineterminator="\n")
                               for f in (result, history, actions)]
        out.writerow(["case","run","ranks","threads","start","end",*outputs])
        detail.writerow(("case run step writer allocated live created removed bonds bound "
                         "active retained components").split())
        events.writerow("case step live bonds new lost joined released changed active".split())
        for key in product((False,True), (2,4,7), "cq", schedules):
            compare(*key, out, detail, events)
            for f in result, history, actions:
                f.flush()
