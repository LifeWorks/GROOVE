"""Compare identical models with passive and synchronized rank entry probes."""
import csv
from hashlib import sha256
from pathlib import Path
from statistics import median
import sys

from reaction_scale import cases, data, numbers

modes = ("base", "observe", "sync")
stamps = ("entry_wait_ns", "open_ns", "initial_frame_ns", "ready_wait_ns")
phases = ("first_wait_ns", "first_step_ns", "remaining_ns", "step_total_ns")
times = stamps + phases + ("from_entry_ns",)


def digest(work):
    # Include scientific outputs, checkpoint manifest/shards and non-time counters.
    h = sha256()
    for path in sorted(p for p in work.rglob("*") if p.is_file()):
        rel = str(path.relative_to(work))
        if rel.startswith("startup-"):
            continue
        h.update(rel.encode() + b"\0")
        if rel.startswith(("exchange-", "traffic-")):
            for r in data(path):
                fields = tuple((k, v) for k, v in r.items() if not k.endswith("_ns"))
                h.update(repr(fields).encode("ascii") + b"\n")
        else:
            h.update(path.read_bytes())
        h.update(b"\0")
    return h.hexdigest()


def rank_timing(run, work, rank, mode, rigid):
    costs = {}
    if mode != "base":
        row, = data(work/f"startup-{rank}.tsv")
        assert (int(row["rank"]), int(row["step"]), row["mode"]) == (rank, 0, mode)
        costs = {k: int(row[k]) for k in stamps}
        assert min(costs.values()) >= 0 and costs["open_ns"] > 0
        for key in ("entry_wait_ns", "ready_wait_ns"):
            assert (costs[key] > 0) == (mode == "sync")
    traffic = numbers(work/f"traffic-{rank}.tsv", range(1, 21))
    exchange = numbers(work/f"exchange-{rank}.tsv", range(1, 21))
    calls = {}
    err = run/f"{work.name}-logs"/"1"/f"rank.{rank}"/"stderr"
    for line in err.read_text().splitlines():
        if line.startswith("collective_profile "):
            _, pid, family, count, ns = line.split()
            assert int(pid) == rank and family not in calls and int(ns) >= 0
            calls[family] = int(count)
    assert calls == dict(scatter=0 if rigid else 2, gather=0, broadcast=int(rigid),
                         alltoall=sum(r["alltoall_calls"] for r in exchange) + (2 if rigid else 4),
                         allgather=sum(r["allgather_calls"] for r in exchange)
                         + (6 if rigid else 5) + 2*(mode == "sync")), (work, rank, calls)
    duration = sum(r["step_ns"] for r in traffic)
    entry = sum(costs.values())
    costs.update(first_wait_ns=exchange[0]["wait_ns"], first_step_ns=traffic[0]["step_ns"],
                 remaining_ns=duration-traffic[0]["step_ns"], step_total_ns=duration)
    if mode != "base":
        costs["from_entry_ns"] = entry + duration
    return costs, calls


def check(run, suite):
    assert __debug__ and suite in ("rigid_scale", "reaction_scale")
    key = ("series", "ranks", "threads")
    with (run/"startup.tsv").open("w") as rows, (run/"spans.tsv").open("w") as spans:
        ranks, groups = [csv.writer(f, delimiter="\t", lineterminator="\n") for f in (rows, spans)]
        ranks.writerow((*key, "repeat", "mode", "rank", "host", *times, "alltoall",
                        "allgather", "domains_sha256", "outputs_sha256"))
        groups.writerow((*key, "mode", *times))
        for series, n, nt in cases:
            hosts = (run/f"placement-{n}-{nt}").read_text().split()
            expected = None
            maxima = {mode: [] for mode in modes}
            for rep in range(1, 4):
                for mode in modes:
                    name = f"{series}-{rep}-{n}-{nt}"
                    if mode != "base":
                        name += "-" + mode
                    work = run/name
                    result = ((run/f"{name}.digest").read_text().strip(), digest(work))
                    if expected is None:
                        expected = result
                    assert expected == result, (name, expected, result)
                    assert {p.name for p in work.glob("startup-*")} == (
                        set() if mode == "base" else {f"startup-{i}.tsv" for i in range(n)})
                    samples = []
                    for rank, host in enumerate(hosts):
                        costs, calls = rank_timing(run, work, rank, mode, suite == "rigid_scale")
                        ranks.writerow((series, n, nt, rep, mode, rank, host,
                                        *(costs.get(k, "-") for k in times),
                                        calls["alltoall"], calls["allgather"], *result))
                        samples.append(costs)
                    maxima[mode].append({k: max(row[k] for row in samples) for k in samples[0]})
            for mode, records in maxima.items():
                groups.writerow((series, n, nt, mode,
                                 *(median(r[k] for r in records) if k in records[0] else "-"
                                   for k in times)))
    print("Verified 108 launches, 252 rank records, 5040 profiled steps", suite)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    check(Path(sys.argv[1]), sys.argv[2])
