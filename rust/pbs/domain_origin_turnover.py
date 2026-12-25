"""Check persistent IDs and signed counters before and after the domain handoff."""
import csv
import re
from itertools import product

from domain_assemblies import digest, root, run
from domain_assembly_turnover import modes, outputs, physical, setup
from domain_origins import check_tail, FORMATS, origin_check, prepare


def read_origin(path, cut, width, labels):
    lines = (path/"restart.rsdat").read_text().splitlines()
    assert lines[0].startswith("NERDSS-RS 44 ")
    _, version, step, n, _, issued, edges, since, total = map(int, lines[1].split())
    assert 0 <= since <= total
    assert version in (18, 24) and step == cut and n <= issued
    states = {}
    for row in lines[3:3+n]:
        i, kind, *sites = row.split()
        assert kind == "0" and len(sites) == 3+4*width and int(i) < issued
        states[int(i)] = int(sites[-1])
    assert len(states) == n
    bound = set()
    for row in lines[3+n:3+n+edges]:
        i, a, j, b = map(int, row.split())
        assert i in states and j in states and i != j and {a, b} == {0, 1}
        bound.update((i, j))
    names = sorted(set(labels.values())-{"bound"})
    counters = dict(zip(names, map(int, lines[-len(names):])))
    text = (path/"restart.dat").read_text()
    marker, = re.findall(r" RX1 ([^\n]+)", text)
    _, t, allocated, size, *ids = marker.split()
    assert list(map(int, [t, allocated, size])) == [cut, issued, n]
    assert list(map(int, ids[:n])) == list(states)
    return states, bound, issued, edges, counters


def compare(folder, mode, labels, cut, path, initial, out, detail):
    states, bound, issued, edges, counters = initial
    for fmt, option, filename in FORMATS:
        prefix = f"{fmt}-{cut}-"
        checkpoints = {cut: (initial, 0, "")}
        for part, grid, threads in (("home", "1x1x1", 1), ("one", "1x1x1", 1),
                                    ("four", "2x2x1", 1), ("tail", "1x2x1", 2)):
            start = 5 if part == "tail" else cut
            end = cut if part == "home" else 10
            parent = prefix+"four" if part == "tail" else None
            source = None if parent else (option, path/filename)
            dest, n = run(folder, start, end, prefix+part, grid, threads, resume=parent, origin=source,
                          hierarchical=part == "four", seed=123)
            data, frames = physical(mode, labels, dest, n, start, end, checkpoints, detail,
                                    period=1, prior=set() if part == "home" else None)
            if parent:
                check_tail(full, data, 5-cut)
                positions, err = 0, 0.
            else:
                positions, err = origin_check(path, data, cut, list(states))
                if part == "one":
                    full = data
                elif part == "four":
                    assert full == data, (folder, cut, fmt, [f for f in full if data.get(f) != full[f]])
            out.writerow([folder.name, cut, fmt, part, start, end, n, threads, issued, len(states),
                          positions, f"{err:.12g}", sum(map(len, frames.values())),
                          *(digest(data[f]) for f in outputs)])


def main():
    with (root/"population_origins.tsv").open("w") as f, (root/"population_cuts.tsv").open("w") as g:
        out, detail = [csv.writer(h, delimiter="\t", lineterminator="\n") for h in (f, g)]
        out.writerow("case cut mode part start end ranks threads issued live points error members".split()+list(outputs))
        detail.writerow(("case label step writer issued live created removed bonds bound active "
                         "retained components").split())
        for mode, sphere in product(modes, (False, True)):
            folder, labels = setup(mode, sphere)
            file = folder/"model.inp"
            file.write_text(file.read_text().replace("trajWrite = 2", "trajWrite = 1"))
            for cut in (1, 4):
                path = prepare(folder, cut)
                initial = read_origin(path, cut, modes[mode], labels)
                compare(folder, mode, labels, cut, path, initial, out, detail)
                f.flush()
                g.flush()


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main()
