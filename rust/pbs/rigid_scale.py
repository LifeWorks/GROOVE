"""Two-node rigid sites. Check rank-local poses before comparing costs."""
from collections import Counter
import csv
from hashlib import sha256
from itertools import product
from math import isfinite
from pathlib import Path
import re
import sys

from reaction_scale import cases, data, exchange, keys, numbers, traffic

events = ("particles complexes bonds regions associations cross releases "
          "migrated migrated_linked replays").split()
fields = events + traffic + exchange


def population(series, ranks):
    return 1024 if series == "strong" else 512*ranks


def coordinates(nx):
    for i, j, k, dx in product(range(nx), range(8), range(8), (-2.5, 2.5)):
        x = (i - nx/2)*96 + (48 if i == 0 else 0) + dx
        yield x, (j - 3.5)*96, (k - 3.5)*96


def prepare(run):
    template = Path("rust/tests/fixtures/sites/homoTrimer-cycle.inp").read_text()
    for series, n in product(("strong", "weak"), (1, 2, 4)):
        count = population(series, n)
        nx = count//128
        text = template
        for old, new in (("A : 2", f"A : {count}"), ("321.47, 321.47, 321.47", f"{96*nx}, 768, 768"),
                         ("checkPoint = 1", "checkPoint = 20"), ("nItr = 11", "nItr = 21"),
                         ("trajWrite = 1", "trajWrite = 10"), ("timeWrite = 1", "timeWrite = 20"),
                         ("restartWrite = 10", "restartWrite = 20")):
            assert text.count(old) == 1
            text = text.replace(old, new)
        (run / f"{series}-{n}.inp").write_text(text)
        lines = [f"ATOM  {i:5} COM    A {i:5}    {x:8.3f}{y:8.3f}{z:8.3f}\n"
                 for i, (x, y, z) in enumerate(coordinates(nx), 1)]
        assert len(lines) == count
        (run / f"{series}-{n}.coords").write_text("".join(lines))


def poses(path, rank, count, frames):
    for row in data(path):
        step = int(row["step"])
        frame = frames[step]
        i, kind, owner = (int(row[k]) for k in ("id", "kind", "complex"))
        assert i in range(count) and i not in frame and kind == 0
        xyz = tuple(float(row[k]) for k in "xyz")
        assert all(abs(x) <= h for x, h in zip(xyz, (48*(count//128), 384, 384)))
        links = []
        for site in row["sites"].split("|"):
            dx, dy, dz, state, peer, slot = site.split(",")
            assert all(isfinite(float(x)) for x in [dx, dy, dz])
            assert (peer == "-") == (slot == "-")
            links.append(None if peer == "-" else (int(peer), int(slot)))
        assert len(links) == 2
        frame[i] = (owner, rank, links, xyz)


def validate_frame(frame, step, totals):
    assert len(frame) == totals["particles"]
    owners = set()
    edges = 0
    if not step:
        for i, center in enumerate(coordinates(len(frame)//128)):
            assert frame[i][3] == center
    for i, (owner, rank, links, _) in frame.items():
        assert frame[owner][:2] == (owner, rank)
        owners.add(owner)
        for j, link in enumerate(links):
            if link is None:
                continue
            p, s = link
            assert p != i and s == 1 - j
            assert frame[p][:2] == (owner, rank) and frame[p][2][s] == (i, j)
            edges += 1
    assert len(owners) == totals["complexes"] and edges == 2*totals["bonds"]


def check(run):
    with (run/"timings.tsv").open("w") as raw, (run/"steps.tsv").open("w") as series, \
            (run/"collectives.tsv").open("w") as calls:
        writer, steps, profile = [csv.writer(f, delimiter="\t", lineterminator="\n")
                                  for f in (raw, series, calls)]
        writer.writerow(keys + fields + ["busiest", "sha256", "events_sha256"])
        steps.writerow(keys + ["step"] + fields)
        profile.writerow(keys[:5] + ["family", "calls", "elapsed_ns"])
        for kind, n, nt in cases:
            count = population(kind, n)
            hosts = (run/f"placement-{n}-{nt}").read_text().split()
            assert len(hosts) == n and len(set(hosts)) == (2 if n == 4 else 1)
            if n == 4:
                assert sorted(Counter(hosts).values()) == [2, 2]
            for rep in range(1, 4):
                name = f"{kind}-{rep}-{n}-{nt}"
                work = run/name
                digest = (run/f"{name}.digest").read_text().strip()
                assert re.fullmatch("[0-9a-f]{64}", digest)
                assert [p.name for p in work.glob("restart-*")] == ["restart-20"]
                assert (work/"restart-20/manifest").is_file()
                frames = {t: {} for t in (0, 10, 20)}
                totals = [Counter() for _ in range(21)]
                records = []
                for rank, host in enumerate(hosts):
                    key = [kind, n, nt, rep, rank, host, count]
                    poses(work/f"particles-{rank}.tsv", rank, count, frames)
                    changes = numbers(work/f"events-{rank}.tsv", range(21))
                    timed = numbers(work/f"traffic-{rank}.tsv", range(1, 21))
                    metrics = numbers(work/f"exchange-{rank}.tsv", range(1, 21))
                    total = Counter()
                    totals[0].update(changes[0])
                    for t, (c, a, b) in enumerate(zip(changes[1:], timed, metrics), 1):
                        totals[t].update(c)
                        row = {**c, **a, **b}
                        total.update(row)
                        steps.writerow(key + [t] + [row[k] for k in fields])
                    err = run/f"{name}-logs"/"1"/f"rank.{rank}"/"stderr"
                    for line in err.read_text().splitlines():
                        if line.startswith("collective_profile "):
                            _, pid, family, amount, cost = line.split()
                            assert int(pid) == rank
                            profile.writerow(key[:5] + [family, int(amount), int(cost)])
                    busiest = max(a["after"] for a in timed)
                    records.append(key + [total[k] for k in fields] + [busiest])
                trajectory = []
                for t, c in enumerate(totals):
                    if t in frames:
                        validate_frame(frames[t], t, c)
                    if t:
                        trajectory.append((c["complexes"], c["bonds"], c["associations"],
                                           c["releases"], c["regions"], c["replays"]//n))
                event_hash = sha256(repr(trajectory).encode("ascii")).hexdigest()
                for record in records:
                    writer.writerow(record + [digest, event_hash])
                print(name, digest, event_hash)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    {"prepare": prepare, "check": check}[sys.argv[2]](Path(sys.argv[1]))
