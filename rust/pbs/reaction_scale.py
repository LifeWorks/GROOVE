"""Prepare a reactive scaling series and verify the original PBS outputs."""
from collections import Counter
import csv
import hashlib
from itertools import product
import math
from pathlib import Path
import re
import sys

cases = tuple(product(("strong", "weak"), (1, 2, 4), (1, 2)))
events = "particles dimers ghosts proposals associations cross releases migrated_dimers".split()
traffic = "rounds messages bytes flags communication_ns step_ns before after partition_ns".split()
exchange = "alltoall_calls allgather_calls idle_routes pack_ns post_ns wait_ns unpack_ns".split()
keys = "series ranks threads repeat rank host count".split()


def population(series, ranks):
    return 2048 if series == "strong" else 1024*ranks


def prepare(run):
    template = Path("rust/tests/fixtures/pair/distributed.inp").read_text()
    for series, n in product(("strong", "weak"), (1, 2, 4)):
        count = population(series, n)
        text = template
        for old, new in (("A : 1", f"A : {count//2}"), ("R : 2", f"R : {count//2}"),
                         ("40,40,40", f"{count//16},128,128"),
                         ("nItr = 33", "nItr = 21"), ("trajWrite = 1", "trajWrite = 10")):
            assert text.count(old) == 1
            text = text.replace(old, new)
        (run/f"{series}-{n}.inp").write_text(text)


def data(file):
    with file.open() as f:
        yield from csv.DictReader(f, delimiter="\t")


def numbers(file, steps):
    rows = [{k: int(v) for k, v in r.items()} for r in data(file)]
    assert [r.pop("step") for r in rows] == list(steps), file
    assert all(v >= 0 for r in rows for v in r.values()), file
    return rows


def check(run):
    seen = {}
    multi = Counter()
    with (run/"timings.tsv").open("w") as raw, (run/"steps.tsv").open("w") as step_file:
        writer = csv.writer(raw, delimiter="\t", lineterminator="\n")
        steps = csv.writer(step_file, delimiter="\t", lineterminator="\n")
        writer.writerow(keys + events + traffic + exchange + ["busiest", "sha256", "events_sha256"])
        steps.writerow(keys + ["step"] + events + traffic + exchange)
        for series, n, nt in cases:
            count = population(series, n)
            hosts = (run/f"placement-{n}-{nt}").read_text().split()
            assert len(hosts) == n and len(set(hosts)) == (2 if n == 4 else 1)
            if n == 4:
                assert sorted(Counter(hosts).values()) == [2, 2]
            for rep in range(1, 4):
                name = f"{series}-{rep}-{n}-{nt}"
                work = run/name
                digest = (run/f"{name}.digest").read_text().strip()
                assert re.fullmatch("[0-9a-f]{64}", digest)
                frames = {t: {} for t in (0, 10, 20)}
                totals = [Counter() for _ in range(21)]
                records = []
                for rank, host in enumerate(hosts):
                    key = [series, n, nt, rep, rank, host, count]
                    for row in data(work/f"particles-{rank}.tsv"):
                        fr = frames[int(row["step"])]
                        i = int(row["id"])
                        assert 0 <= i < count and i not in fr
                        xyz = tuple(float(row[k]) for k in "xyz")
                        assert all(abs(x) <= h for x, h in zip(xyz, (count/32, 64, 64)))
                        kind = int(row["kind"])
                        assert kind == int(i >= count//2)
                        fr[i] = kind, xyz, None if row["partner"] == "-" else int(row["partner"])
                    changes = numbers(work/f"events-{rank}.tsv", range(21))
                    timed = numbers(work/f"traffic-{rank}.tsv", range(1, 21))
                    metrics = numbers(work/f"exchange-{rank}.tsv", range(1, 21))
                    total = Counter()
                    totals[0].update(changes[0])
                    for t, (c, a, b) in enumerate(zip(changes[1:], timed, metrics), 1):
                        assert c["particles"] == a["before"] == a["after"]
                        assert a["partition_ns"] == 0
                        assert b["alltoall_calls"] == 2*a["rounds"]
                        assert b["allgather_calls"] == 2*a["flags"]
                        assert b["idle_routes"] <= a["rounds"]
                        assert a["step_ns"] >= a["communication_ns"] > 0
                        totals[t].update(c)
                        row = {**c, **a, **b}
                        total.update(row)
                        steps.writerow(key + [t] + [row[k] for k in events+traffic+exchange])
                    err = (run/f"{name}-logs"/"1"/f"rank.{rank}"/"stderr").read_text()
                    calls = {s.split()[2]: int(s.split()[3]) for s in err.splitlines()
                             if s.startswith("collective_profile ")}
                    assert calls["broadcast"] == calls["gather"] == 0
                    assert calls["alltoall"] == total["alltoall_calls"] + 4
                    assert calls["allgather"] == total["allgather_calls"] + 5
                    busiest = max(a["after"] for a in timed)
                    records.append(key+[total[k] for k in events+traffic+exchange]+[busiest])
                trajectory = []
                prior = 0
                for t, c in enumerate(totals):
                    assert c["particles"] == count
                    prior += c["associations"] - c["releases"]
                    assert prior == c["dimers"] and 0 <= 2*prior <= count
                    trajectory.append((prior, c["associations"], c["releases"]))
                    if t in frames:
                        state = frames[t]
                        assert len(state) == count
                        pairs = 0
                        for i, (kind, xyz, peer) in state.items():
                            if peer is None:
                                continue
                            other, position, back = state[peer]
                            assert back == i and kind != other
                            assert abs(math.dist(position, xyz) - 2) <= 1e-8
                            pairs += 1
                        assert pairs == 2*prior
                summed = sum(totals, Counter())
                assert summed["associations"] and summed["releases"]
                if n > 1:
                    multi.update(summed)
                event_hash = hashlib.sha256(repr(trajectory).encode("ascii")).hexdigest()
                for record in records:
                    writer.writerow(record + [digest, event_hash])
                assert seen.setdefault(count, (digest, event_hash)) == (digest, event_hash), name
                print(name, digest, summed["associations"], summed["releases"])
    assert multi["cross"] and multi["migrated_dimers"]


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    {"prepare": prepare, "check": check}[sys.argv[2]](Path(sys.argv[1]))
