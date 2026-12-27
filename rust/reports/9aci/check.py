"""Check the archived rank placement, comparisons and timing aggregates."""
from collections import Counter, defaultdict
import csv
from pathlib import Path
from statistics import median

here = Path(__file__).resolve().parent


def rows(name):
    with (here / name).open() as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def check():
    jobs = rows("receipts.tsv")
    assert len(jobs) == 7
    for r in jobs:
        job = r["job"]
        assert r["state"] == "F"
        assert int(r["exit"]) == {"375891": 13, "375892": 143, "375904": 1}.get(job, 0)
        assert (here / (job+".log.txt")).read_text().strip().endswith("exit="+r["exit"])
    smoke = rows("smoke.tsv")
    assert len(smoke) == 13 and "restart.rsdat" in {r["file"] for r in smoke}
    assert all(set(list(r.values())[2:]) == {"1"} for r in smoke)
    checks = rows("375905.host_check.tsv")
    assert len(checks) == 1206 and sum(r["physical"] != r["inherited"] for r in checks) == 603
    assert rows("375902.events.tsv") == rows("375905.events.tsv")
    assert rows("375902.files.tsv") == rows("375905.files.tsv")
    cases = Counter(r["case"] for r in rows("375905.files.tsv"))
    assert cases == dict(four=36, resume=17, free=11, free_resume=11, binding=11)
    for r in rows("375905.events.tsv"):
        expected = (31, 20, 23, 5) if r["case"] == "four" else (16, 12, 16, 4)
        assert tuple(int(r[k]) for k in ("proposals", "cross", "releases", "migrations")) == expected
    all_digests = {}
    for job, n in [(375902, 1), (375905, 2)]:
        def read(name):
            return rows(f"{job}.{name}.tsv")
        hosts = {s.split()[1] for s in (here / f"{job}.allocation.txt").read_text().splitlines()}
        assert len(hosts) == n
        places = {}
        for r in read("placement"):
            mask = r["cpus"].split(",")
            assert r["host"] in hosts and len(mask) == int(r["threads"])
            key = (r["ranks"], r["threads"], r["rank"])
            assert key not in places
            places[key] = r["host"]
        if n == 2:
            assert all(places[r["ranks"], r["threads"], r["rank"]] == r["physical"] for r in checks)
        def run_id(r):
            return tuple(r[k] for k in ("case", "engine", "ranks", "threads", "rep"))
        times = defaultdict(lambda: Counter())
        counts = {}
        for r in read("calls"):
            key = (r["case"], r["ranks"], r["threads"], r["rank"], r["operation"])
            assert counts.setdefault(key, r["calls"]) == r["calls"]
            times[run_id(r)][r["rank"]] += int(r["ns"])
        repeated = defaultdict(list)
        launches = read("runs")
        assert len(times) == len(launches) == (84 if n == 1 else 75)
        for r in launches:
            assert all_digests.setdefault(r["case"], r["digest"]) == r["digest"]
            assert int(r["files"]) == cases[r["case"]]
            durations = times[run_id(r)]
            assert len(durations) == int(r["ranks"])
            assert max(durations.values()) == int(r["slowest_rank_collectives_ns"])
            if r["case"] == "binding":
                repeated[r["engine"], r["ranks"], r["threads"]].append((int(r["elapsed_ns"]), max(durations.values())))
        assert len(repeated) == len(read("summary")) == 3 * (9 - n)
        for r in read("summary"):
            samples = repeated.pop((r["engine"], r["ranks"], r["threads"]))
            assert len(samples) == int(r["runs"]) == 3
            assert [median(s)/1e9 for s in zip(*samples)] == [
                float(r["median_wall_s"]), float(r["median_slowest_collectives_s"])]
        assert not repeated
    print("7 receipts, 13 smoke files, 159 launches, 86 output digests and 45 timing summaries verified")


if __name__ == "__main__":
    check()
