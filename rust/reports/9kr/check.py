"""Check the registered track histories and classify first differences independently."""
from collections import Counter, defaultdict
import csv
from hashlib import sha256
from itertools import product
import math
from pathlib import Path
import re
import sys

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parents[1]/"pbs"))
from fiber_seams import keys, radius, table

orders = ("ARB", "RAB", "BRAS", "BSRA")
seeds = (1, 2, 7, 17, 123, 832, 29, 83)
comparisons = {"fresh": ("cpp", "direct"), "import": ("import", "direct"),
               "return": ("return", "direct"), "parent": ("import", "cpp")}
columns = ("counts", "xyz", "links", "rng")


def pairs(text):
    values = {tuple(map(int, item.split("-"))) for item in text.split(",")} if text != "-" else set()
    assert keys(values) == text
    return values


def inspect(stream, frames, cut, names, summary):
    first = {"cpp": 1, "direct": 1, "return": cut+1, "import": cut}[stream]
    assert list(frames) == list(range(first, 33))
    bulk = {i for i, label in enumerate(names) if label == "B"}
    axial = set(range(len(names))) - bulk
    old = set()
    previous = {}
    summary["histories"] += 1
    for step, row in frames.items():
        bound, lost, hits, deep = [pairs(row[k]) for k in ("bonds", "lost", "conflicts", "deep")]
        assert lost == old-bound
        assert row["rng"] == "-" if stream == "import" and step == cut else re.fullmatch(
            "[0-9a-f]{64}", row["rng"])
        free_b, free_t = bulk.copy(), axial.copy()
        for i, j in bound:
            free_b.remove(i)
            free_t.remove(j)
            if i in previous and previous[i] != j:
                assert i not in dict(old)
                summary["partner_changes"] += 1
                summary["track_changes"] += int(names[j] != names[previous[i]])
            previous[i] = j
        available = set(product(free_b, free_t))
        assert len(available) == int(row["free"])
        assert deep <= hits <= available
        nearest, error = float(row["nearest"]), float(row["bound_error"])
        assert (math.isfinite(nearest) and nearest >= 0) if available else nearest == math.inf
        assert (nearest < radius) == bool(hits) and (nearest < 2-2e-9) == bool(deep)
        assert math.isfinite(error) and error >= 0
        if stream in ("direct", "import"):
            assert not hits
        summary["max_error"] = max(summary["max_error"], error)
        summary["frames"] += 1
        summary["both_bound"] += int(len(bound) == 2)
        summary["both_free"] += int(not bound)
        summary["free_B_steps"] += len(free_b)
        summary["free_pairs"] += len(available)
        summary["breaks"] += len(lost)
        summary["both_break"] += int(len(lost) == 2)
        summary["bad_frames"] += int(bool(hits))
        summary["bad_pairs"] += len(hits)
        summary["deep_frames"] += int(bool(deep))
        old = bound


def compare(row, mode, streams, results):
    src, ref = comparisons[mode]
    cut = int(row["cut"])
    differences = [row[mode+"_"+item] for item in columns]
    if src not in streams:
        assert src == "import" and differences == ["na"]*4
        return "rejected"
    start = {"fresh": 0, "return": cut, "parent": cut, "import": cut}[mode]
    assert all(x == "-" or start+(mode == "return" and k != "counts") <= int(x) <= 32
               for x, k in zip(differences, columns))
    for index, field in [(2, "bonds"), (3, "rng")]:
        first = next((str(t) for t, item in streams[src].items()
                      if not (field == "rng" and item[field] == "-")
                      and item[field] != streams[ref][t][field]), "-")
        assert first == differences[index], (row["case"], mode, field, first)
    if differences == ["-"]*4:
        return "exact"
    t = min(int(x) for x in differences if x != "-")
    left, right = streams[src][t], streams[ref][t]
    old = streams[src].get(t-1)
    if src == "import" and t == cut:
        old = streams["cpp"][cut-1]
    if mode == "return" and t == cut+1:
        old = streams["direct"][cut]
    assert old is not None
    prior = pairs(old["bonds"])
    sampled = "-" not in (left["rng"], right["rng"])
    assert sampled == (src != "import" or t > cut)
    same_rng = int(left["rng"] == right["rng"]) if sampled else "na"
    if t == cut and src == "import":
        assert left["bonds"] == streams["cpp"][cut]["bonds"]
        assert differences[3] == "-" or int(differences[3]) > t
    exposed = pairs(left["conflicts"]) | pairs(right["conflicts"])
    released = prior - pairs((right if mode == "parent" else left)["bonds"])
    assert mode not in ("fresh", "return", "parent") or t > 1
    results.writerow([row["case"], mode, cut, t, *differences, keys(prior), left["bonds"],
                      right["bonds"], left["nearest"], right["nearest"], keys(exposed),
                      keys(released), same_rng,
                      sum(any(a == i for i, _ in released) for a, _ in exposed),
                      sum(any(b == j for _, j in released) for _, b in exposed)])
    return "conflict" if exposed else "other"


def main(folder):
    log = (here/"343971.log.txt").read_text()
    assert log.endswith("exit=0\n")
    for path in (here/"crowd.tsv", here/"crowd_steps.tsv"):
        digest = sha256(path.read_bytes()).hexdigest()
        assert any(line.startswith(digest+"  ")
                   and line.endswith("/"+path.name) for line in log.splitlines()[-3:])
    cases = table(here/"crowd.tsv")
    frames = defaultdict(lambda: defaultdict(dict))
    for sample in table(here/"crowd_steps.tsv"):
        track = frames[sample["case"]][sample["origin"]]
        step = int(sample["step"])
        assert step not in track
        track[step] = sample
    assert len(cases) == len(frames) == 192
    summary = defaultdict(Counter)
    counts = defaultdict(Counter)
    folder.mkdir(exist_ok=True)
    with (folder/"first.tsv").open("w") as f:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        out.writerow("case mode cut first counts xyz links rng prior source reference nearest_src "
                     "nearest_ref conflicts released same_rng released_B released_axial".split())
        for row, (order, spacing, rate, seed) in zip(cases, product(orders, (4, 16), ("0", "1e7", "1e9"), seeds)):
            direction = "diagonal" if seeds.index(seed) % 2 else "y"
            cut = 3 if seed in (1, 17, 123, 29) else 8
            name = f"{order}-{direction}-{rate}-{seed}-{spacing}"
            assert list(row.values())[:8] == [name, order, str(spacing), rate, str(seed), str(cut), "ok", "1"]
            streams = frames.pop(name)
            rejected = row["imported"] == "0"
            assert row["returned"] == "1" and row["imported"] in ("0", "1")
            assert set(streams) == ({"cpp", "direct", "return"} if rejected else
                                    {"cpp", "direct", "return", "import"})
            assert row["reason"] == ("overlapping free pair" if rejected else "-")
            assert bool(pairs(streams["cpp"][cut]["conflicts"])) == rejected
            for origin, history in streams.items():
                inspect(origin, history, cut, "".join(k*2 for k in order), summary[origin])
            for mode in comparisons:
                result = compare(row, mode, streams, out)
                for group in ("all", rate, spacing, order):
                    counts[mode, group][result] += 1
    assert not frames
    with (folder/"matches.tsv").open("w") as f:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        values = ["exact", "conflict", "other", "rejected"]
        out.writerow(["mode", "group", *values])
        for key, count in counts.items():
            out.writerow([*key, *(count[k] for k in values)])
    with (folder/"history.tsv").open("w") as f:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        fields = "histories frames both_bound both_free free_B_steps free_pairs breaks both_break " \
                 "partner_changes track_changes bad_frames bad_pairs deep_frames max_error"
        out.writerow(["origin", *fields.split()])
        for origin, count in summary.items():
            out.writerow([origin, *(count[k] for k in fields.split())])


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main(Path(sys.argv[1]))
