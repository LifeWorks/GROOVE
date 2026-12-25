"""Mix three state conversions on one site with a regional handoff."""
import csv
from itertools import product
import re

from domain_plane import compare, configure, root, LAYOUTS, EQUAL, FIELDS, at_or_after
import plane_series

EXTRA = (
    ("fresh", "1x1x1", 1, 0, 10, None, ""),
    ("plain", "1x1x1", 1, 1, 10, "one", ""),
    ("plain_many", "2x1x2", 1, 1, 10, "four", ""),
    ("pair", "2x2x1", 1, 1, 2, "go", "middle+active"),
    ("paused", "1x2x1", 2, 2, 2, "pair", "middle+active+offR"),
    ("through", "1x1x1", 1, 2, 10, "pair", "middle+active+offR+onR"),
    ("through_many", "1x3x1", 1, 2, 10, "paused", "middle+active+offR+onR"),
)
MATCHES = dict(EQUAL, plain_many="plain", through_many="through")


def prepare(version, second, order, label):
    folder = root/f"{second}-{order}-{label}"
    plane_series.setup(folder, 3, order, label, "123")
    inp = folder/"model.inp"
    expr = r"(syn\(pi\) \+ pip2\(head~P\) -> syn\(pi\) \+ pip2\(head~Q\)\s+onRate3Dka\s*=\s*)\S+"
    text, n = re.subn(expr, lambda m: m[1]+second, inp.read_text())
    assert n == 1
    inp.write_text(text)
    for name, value in (("offR", "0"), ("onR", "1e7")):
        (folder/name).write_text("start reactions\nsyn(pi) + pip2(head~Q) -> syn(pi) + pip2(head~R)\n"
                                 f"onRate3Dka = {value}\nend reactions\n")
    return configure(folder, version, ("middle", "active", "offR", "onR"))


def inspect(data, version, second, label, floor, start, end):
    plane = [line.split("\t") for line in data["domains"] if line.split("\t")[2] == "0"]
    assert [int(row[0]) for row in plane] == list(range(start, end+1))
    counts = list(csv.DictReader(data["counts"]))
    obs = list(csv.DictReader(data["observables"]))
    assert len(obs) == end-max(0, start-1) and len(counts) >= len(obs)
    result = []
    for row in plane:
        t = int(row[0])
        site = row[-1].split(",")
        assert abs(float(row[5])-floor) <= 1e-8 and site[4] == "-"
        state = int(site[3])
        assert state <= t
        prior = result[-1][1] if result else state
        current, counters = (plane_series.inspect(counts[t-end-1], obs[t-end-1], 3, label, prior, t)
                             if t else (0, [0]*3))
        assert current == state
        result.append([t, state, *counters])
    return result


def suffix(saved):
    direct, split = saved["fresh"], saved["plain"]
    assert split["domains"] == at_or_after(direct["domains"], 1)
    assert split["complexes"] == at_or_after(direct["complexes"], 2)
    assert split["changes"] == [r for r in direct["changes"] if int(r.split(",")[0][4:]) > 1]
    assert split["cif"] == direct["cif"]
    for k in ("counts", "observables"):
        assert split[k][0] == direct[k][0] and split[k][-10:] == direct[k][-10:]


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    with (root/"domain_series.tsv").open("w") as f, (root/"series_events.tsv").open("w") as g:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        steps = csv.writer(g, delimiter="\t", lineterminator="\n")
        keys = "rate version second order label part".split()
        out.writerow(keys + ("grid threads start end edits regions associations cross releases migrated "
                             "migrated_linked replays rounds bytes max_bonds").split() + FIELDS)
        steps.writerow(keys + "step state pip2P visitQ visitR".split())
        for params in product((44,), ("10", "10000"), ("forward", "reverse"), ("distinct", "shared", "silent")):
            suffix(compare(params, out, steps, prepare, inspect, LAYOUTS+EXTRA, MATCHES))
            f.flush()
            g.flush()
