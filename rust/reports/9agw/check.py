"""Review the recorded successes and expected failures without launching MPI."""
import csv
from collections import Counter, defaultdict
from hashlib import sha256
from pathlib import Path

ROOT = Path(__file__).resolve().parent
STACKS = {"ompi4", "ompi5", "rsmpi4", "rsmpi5", "mpich"}


def table(path):
    with (ROOT / path).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def check():
    if not __debug__:
        raise RuntimeError("Run without Python -O to retain the evidence checks")
    receipts = {r["job"]: r["exit"] for r in table("receipts.tsv")}
    assert receipts == {"377239": "1", "377241": "0", "377243": "0"}
    for job, status in receipts.items():
        assert (ROOT / f"{job}.log.txt").read_text().splitlines()[-1] == "exit=" + status
    assert "ranks disagree on command arguments" in (ROOT / "377239.rejected.txt").read_text()
    files = defaultdict(dict)
    for r in table("377239.files.tsv"):
        files[r["case"]][r["file"]] = r["sha256"]
    launches = table("377239.runs.tsv")
    assert Counter(r["case"] for r in launches) == {
        "contact": 18, "four": 5, "resume": 5, "population": 5, "free": 5, "free_resume": 5}
    for r in launches:
        expected = files[r["case"]]
        assert int(r["files"]) == len(expected)
        assert r["digest"] == sha256(repr(expected).encode()).hexdigest()
    edges = table("377239.restart_edges.tsv")
    assert len(edges) == 5 and {r["writer"] for r in edges} == {r["reader"] for r in edges} == STACKS
    writers = {r["reader"]: r["writer"] for r in edges}
    for r in edges:
        assert (r["from_ranks"], r["to_ranks"], r["workers"]) == ("4", "2", "2")
    readers = table("377239.readers.tsv")
    serial = {r["command"]: r["digest"] for r in readers if r["engine"] == "serial"}
    assert len(serial) == 6 and len(readers) == 36
    for engine, source in writers.items():
        assert {r["command"]: r["digest"] for r in readers
                if r["engine"] == engine and r["source"] == source} == serial

    [oracle] = [r for r in table("../9dj/rules.tsv") if
                (r["model"], r["seed"], r["layout"]) == ("three", "1", "four")]
    events = table("377239.events.tsv")
    assert len(events) == 10
    for case in ("four", "resume"):
        group = [r for r in events if r["case"] == case]
        assert {r["engine"] for r in group} == STACKS
        for key in ("ranks", "proposals", "cross", "releases", "migrations",
                    "frames_sha256", "events_sha256", "histories_sha256"):
            assert {r[key] for r in group} == {oracle[key] if case == "four" else group[0][key]}
    population = table("377239.population.tsv")
    assert {r["engine"] for r in population} == STACKS
    for r in population:
        assert float(r["max_error"]) <= 1e-11 and r["shards"] == "12"
    for key in ("frames", "counts", "observables", "centers", "histogram", "cif"):
        assert len({r[key] for r in population}) == 1

    reference = (ROOT.parent / "9fb/metrics.tsv").read_bytes()
    assert len(reference.splitlines()) == 8192
    assert (ROOT / "377241.log.txt").read_text().count(sha256(reference).hexdigest()) == 4
    assert (ROOT / "377241.intervals.tsv").read_bytes() == (ROOT.parent / "9fb/intervals.tsv").read_bytes()
    intervals = table("377241.intervals.tsv")
    assert len(intervals) == 17 and all(r["pass"] == "1" for r in intervals)
    aborts = table("377243.aborts.tsv")
    assert len(aborts) == 15
    for fault in ("disagree", "parse", "workers"):
        assert {r["engine"] for r in aborts if r["fault"] == fault} == STACKS
    for r in aborts:
        assert r["exit"] == "1" and int(r["elapsed_ns"]) < 4_000_000_000
        if r["fault"] == "workers":
            assert r["reporting_ranks"] == "1"
    print("PASS 43 positive runs, 5 restart edges, 36 reads, 8192 seed pairs, 17 intervals, 15 errors")


if __name__ == "__main__":
    check()
