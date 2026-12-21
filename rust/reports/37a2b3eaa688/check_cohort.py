"""Check the 200,000-step cohort against its replay and checkpoint records."""
import csv
import gzip
import sys
from collections import Counter
from pathlib import Path

base = Path(__file__).resolve().parent
end = 200_000
seeds = range(193, 225)
blocks = range(end // 10_000)
model = gzip.decompress((base / "model.inp.gz").read_bytes())
prior = gzip.decompress((base.parent / "e2e89a33e784/model.inp.gz").read_bytes())
assert model == prior.replace(b"nItr = 150001", b"nItr = 200001")

if "--local" in sys.argv:
    root = base.parents[2] / "target/pbs"
    jobs = {n: root / f"316{n}.bcm11" for n in (175, 176, 178, 179, 180)}
    for n, job in jobs.items():
        log = (job / "job.log").read_text().splitlines()
        assert log[-1] == "exit=0"
        if n != 178:
            assert "Testing git archive 37a2b3eaa68828fd5cb74728b5b86e93d20fddb2" in log
    for name in ("observations.tsv.gz", "coverage.tsv"):
        assert (base / name).read_bytes() == (jobs[178] / name).read_bytes()
    assert model == (jobs[178] / "model.inp").read_bytes()
    assert (base / "loss.tsv").read_bytes() == b"".join(
        (jobs[n] / "loss.tsv").read_bytes() for n in (179, 180)
    )

# Match the particle and the last released site in each replay.
replayed, last = {}, {}
for line in (base / "loss.tsv").read_text().splitlines():
    tag, *values = line.split()
    seed, step, particle, a, b = map(int, values)
    key = seed, step, particle
    assert tag in ("lost", "last_site")
    table = replayed if tag == "lost" else last
    assert key not in table
    table[key] = (a, b)
assert replayed.keys() == last.keys()
for key, (start, duration) in replayed.items():
    assert start + duration == key[1] and start <= last[key][1] < key[1]
losses = Counter((s, t, a) for (s, t, _), (a, _) in replayed.items())
releases = Counter((s, t, a) for (s, t, _), (_, a) in last.items())

spans = {"age": Counter(), "site": Counter()}
sessions, changes, exposure, attached, samples = (Counter() for _ in range(5))
with gzip.open(base / "observations.tsv.gz", "rt") as src:
    for line in src:
        tag, *values = line.split()
        seed, *v = map(int, values)
        assert seed in seeds
        if tag == "population":
            block, live, bound, n = v
            assert block in blocks and 0 <= bound <= live and n > 0
            samples[seed, block] += n
            attached[seed, block] += bound * n
        elif tag in spans:
            start, duration, event = v
            stop = start + duration
            assert 0 < start < stop <= end + 1 and event == int(stop <= end)
            spans[tag][duration, event] += 1
            sessions[seed, tag, event] += 1
            # Half-open lifetimes. The first checkpoint after a release omits it.
            changes[seed, tag, (start + 4999) // 5000] += 1
            changes[seed, tag, (stop + 4999) // 5000] -= 1
            key = seed, stop, start
            if tag == "age":
                if event:
                    losses[key] -= 1
                for block in range((start - 1) // 10000, (stop - 2) // 10000 + 1):
                    lo = 1 + block * 10000
                    exposure[seed, block] += min(stop, lo + 10000) - max(start, lo)
            elif event and releases[key] > 0:
                releases[key] -= 1
        else:
            assert tag in ("edit", "group")
assert not any(losses.values()) and not any(releases.values())
assert samples == Counter({(s, b): 10000 for s in seeds for b in blocks})
assert attached == exposure

active = Counter()
with (base / "coverage.tsv").open() as src:
    rows = list(csv.DictReader(src, delimiter="\t"))
expected = [(s, t) for s in seeds for t in range(5000, end + 1, 5000)]
assert [(int(r["seed"]), int(r["step"])) for r in rows] == expected
for (s, t), row in zip(expected, rows):
    for tag, column in (("age", "bodies"), ("site", "sites")):
        active[s, tag] += changes[s, tag, t // 5000]
        assert active[s, tag] == int(row[column])

print("seed", "attached_steps", "lost", "censored", "site_loss", "site_censored", sep="\t")
for s in seeds:
    print(s, sum(exposure[s, b] for b in blocks),
          *(sessions[s, tag, e] for tag in spans for e in (1, 0)), sep="\t")
for tag, counts in spans.items():
    risk = sum(counts.values())
    events = sum(n for (_, event), n in counts.items() if event)
    print(tag, "events", events, "censored", risk - events)
    survival, median = 1.0, None
    for d in sorted({d for d, _ in counts} | set(range(50000, end + 1, 50000))):
        if not risk:
            break
        survival *= 1 - counts[d, 1] / risk
        if median is None and survival <= 0.5:
            median = d
        if d % 50000 == 0 or d == median:
            print(tag, d, "at risk", risk, "survival", f"{survival:.8f}")
        risk -= counts[d, 1] + counts[d, 0]
    assert risk == 0
    print(tag, "median steps", median)
print(len(rows), "checkpoints,", sum(exposure.values()), "attached steps")
