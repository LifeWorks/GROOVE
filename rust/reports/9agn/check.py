"""Check archived startup, CPU binding, profile and output records without rerunning MPI."""
from collections import defaultdict
import csv
import hashlib
from pathlib import Path

here = Path(__file__).resolve().parent
key = "case engine nodes ranks threads rep".split()
families = {"alltoall", "allgather", "broadcast", "gather", "scatter"}


def table(path):
    with path.open() as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def ident(row):
    return tuple(row[k] for k in key)


def verify(directory, job):
    assert __debug__

    def rows(kind):
        return table(directory / f"{job}.{kind}.tsv")

    assert (directory / f"{job}.log.txt").read_text().splitlines()[-1] == "exit=0"
    plan = {r["host"]: r["cpus"].split(",") for r in rows("cpu_plan")}
    assert len(plan) == 2 and all(len(set(c)) == 8 for c in plan.values())
    hosts = [r.split()[1].split(".")[0] for r in (directory / f"{job}.allocation.txt").read_text().splitlines()]
    assert hosts == list(plan)
    files = defaultdict(dict)
    for row in rows("files"):
        group = files[row["case"]]
        assert row["file"] not in group
        group[row["file"]] = row["sha256"]
    clocks, stats = defaultdict(dict), defaultdict(dict)
    for row in rows("clocks"):
        k = ident(row)
        rank = int(row["rank"])
        assert rank not in clocks[k]
        clocks[k][rank] = row
    for row in rows("calls"):
        k = ident(row), int(row["rank"])
        assert row["operation"] not in stats[k]
        stats[k][row["operation"]] = (int(row["calls"]), int(row["ns"]))
    timings = {ident(r): r for r in rows("timings")}
    seen, patterns = set(), {}
    for run in rows("runs"):
        k = ident(run)
        assert k not in seen
        seen.add(k)
        case, engine = k[:2]
        local = engine in {"serial", "rayon"}
        nodes, ranks, threads = map(int, k[2:5])
        ppn = ranks // nodes
        assert ppn * nodes == ranks and ppn * threads <= 8
        assert int(run["files"]) == len(files[case]) > 0
        assert run["digest"] == hashlib.sha256(repr(files[case]).encode()).hexdigest()
        assert set(clocks[k]) == set(range(ranks))
        init, solve, collective, counts = [], [], [], []
        for rank, c in clocks[k].items():
            host = hosts[rank // ppn]
            assert c["physical"] == host
            start = (rank % ppn) * threads
            assert c["cpus"].split(",") == plan[host][start:start+threads]
            ops = stats.pop((k, rank), {})
            assert set(ops) == (set() if local else families)
            counts += sorted((rank, name, values[0]) for name, values in ops.items())
            collective.append(sum(v[1] for v in ops.values()))
            init.append(int(c["init_ns"]))
            solve.append(int(c["solve_ns"]))
        t = timings[k]
        assert (max(init), max(solve)) == (int(t["max_init_ns"]), int(t["max_solve_ns"]))
        assert max(collective) == int(run["slowest_rank_collectives_ns"])
        if local:
            assert max(collective + init + solve) == int(t["startup_ns"]) == 0
        else:
            pattern = case, nodes, ranks, threads
            assert patterns.setdefault(pattern, counts) == counts
            startup = int(clocks[k][0]["ready_epoch_ns"]) - int(t["start_epoch_ns"])
            assert startup == int(t["startup_ns"]) and 0 < startup < int(run["elapsed_ns"])
            assert min(init + solve) > 0
    assert not stats and seen == clocks.keys() == timings.keys()
    assert len(seen) == len(rows("timings"))
    return seen


def correctness():
    receipts = table(here / "receipts.tsv")
    assert [(r["job"], r["exit"]) for r in receipts] == [
        ("377103", "1"), ("377111", "1"), ("377114", "1"), ("377116", "0")]
    before = (here / "377111.placement.txt").read_text()
    assert "four-mpich-2-4-1-0 2 n049 0 " in before and "four-ompi4-2-4-1-0 2 n049 64 " in before
    assert (here / "377116.bindings.txt").read_text().count("new affinity list: 64\n") == 3
    seen = verify(here, "377116")
    engines = {"ompi4", "ompi5", "rsmpi4", "rsmpi5", "mpich"}
    layouts = [(nodes, ranks, 1) for nodes in (1, 2) for ranks in (1, 2, 4, 8) if ranks >= nodes]
    layouts += [(1, 4, 2), (2, 4, 2)]
    expected = {("contact", b, *map(str, shape), "0") for b in ("ompi4", "ompi5") for shape in layouts}
    for case, layout in [("four", ("4", "1")), ("resume", ("2", "2")),
                         ("free", ("4", "1")), ("free_resume", ("2", "2"))]:
        expected.update((case, b, "2", *layout, "0") for b in engines)
    assert expected == seen
    reference = next(r for r in table(here.parent / "9dj/rules.tsv")
                     if (r["model"], r["seed"], r["layout"]) == ("three", "1", "four"))
    events = table(here / "377116.events.tsv")
    for case, counts in [("four", (31, 20, 23, 5)), ("resume", (16, 12, 16, 4))]:
        group = [r for r in events if r["case"] == case]
        assert {r["engine"] for r in group} == engines and len(group) == 5
        for k in ("frames_sha256", "events_sha256", "histories_sha256"):
            assert len({r[k] for r in group}) == 1
            if case == "four":
                assert group[0][k] == reference[k]
        for row in group:
            assert tuple(int(row[k]) for k in "proposals cross releases migrations".split()) == counts
    readers = table(here / "377116.readers.tsv")
    for cmd in ("counts", "histogram", "xyz", "join-counts", "join-histogram", "join-xyz"):
        group = [r for r in readers if r["command"] == cmd]
        assert {r["engine"] for r in group} == engines | {"serial"} and len(group) == 6
        assert len({r["digest"] for r in group}) == 1
    print("38 launches, 134 rank placements, 670 collective profiles, 10 domain checks and 36 reader checks passed")


if __name__ == "__main__":
    correctness()
