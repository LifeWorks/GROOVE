"""Trace selected serial controls with the exact same initial centers and inputs."""
import csv
from itertools import islice
from pathlib import Path
import sys

from explicit_rates import root, rust, invoke, outputs, rows
from series_control import measure, state

sys.path.insert(0, str(Path("rust/reports/9nk").resolve()))
from check import sample


def load(name):
    with Path("rust/reports", name).open() as f:
        return {int(r["seed"]): r for r in csv.DictReader(f, delimiter="\t")}


def trace(folder, mode):
    visits, proposals = {}, {}
    for line in (folder/(mode+".log")).read_text().splitlines():
        if line.startswith("visit "):
            _, t, visitor, distance, draw, threshold, prior = line.split()
            visits[int(t), visitor] = (distance, draw, threshold, prior)
        elif line.startswith("proposal "):
            _, t, visitor, after, rejection = line.split()
            proposals[int(t), visitor] = (after, rejection)
    assert proposals.keys() <= visits.keys()
    for (t, visitor), data in visits.items():
        yield [folder.name, mode, t, visitor, *data, *proposals.get((t, visitor), ("-", "-"))]


def run(seed, pair, earlier, visits):
    folder = root/str(seed)
    stats = measure(seed)
    if earlier:
        assert list(map(str, stats)) == list(earlier.values())[1:]
    cmd = [rust, "-f", "model.inp", "-c", "coords.txt", "-s", str(seed), "--out", "ordinary", "--until", "10"]
    assert not invoke(folder, "ordinary", cmd)
    ordinary, compatibility = folder/"ordinary", folder/"full"
    history = "".join(str(state(r)) for r in rows(ordinary, outputs[0])[2:])
    assert (history, stats[4]) == pair, (seed, history, stats[4], pair)
    visits.writerows(trace(folder, "ordinary"))
    visits.writerows(trace(folder, "full"))
    xyz, rng = [], []
    for parent in (ordinary, compatibility):
        data = (parent/outputs[2]).read_bytes().splitlines()
        assert len(data) == 198
        xyz.append([data[k:k+18] for k in range(0, 198, 18)])
        rng.append([(parent/f"RESTARTS/rng_state{t}").read_bytes()[:4996] for t in range(1,11)])
    equal = lambda files: "".join("1" if a == b else "0" for a, b in zip(*files))
    return [history, equal(xyz), equal(rng), *stats]


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    earlier = load("9nk/review/control.tsv")
    modes = load("9nl/modes.tsv")
    expected = {seed: (s, s) for seed, s, _ in islice(sample(), 128)}
    expected.update({seed: (row["default"], row["compatibility"]) for seed, row in modes.items()})
    with (root/"control.tsv").open("w") as f, (root/"visits.tsv").open("w") as g:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        visits = csv.writer(g, delimiter="\t", lineterminator="\n")
        out.writerow(["seed", "ordinary", "same_xyz", "same_rng_modes", *list(earlier[58001])[1:]])
        visits.writerow("seed mode step visitor distance draw threshold before after rejection".split())
        for seed in sorted(expected):
            print(seed, flush=True)
            result = run(seed, expected[seed], earlier.get(seed), visits)
            out.writerow([seed, *result])
            f.flush()
            g.flush()
            print(*result[:14], flush=True)
