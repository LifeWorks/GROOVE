"""Verify Open MPI's binding report in each measured per-rank stderr log."""
import csv
import re
from pathlib import Path


def placement(job, timing):
    label, ranks, threads, repeat, rank, host = (timing[k] for k in KEYS)
    folder = f"{label}-{repeat}-{ranks}-{threads}-logs"
    path = job / folder / "1" / f"rank.{rank}" / "stderr"
    lines = [line for line in path.read_text().splitlines() if "MCW rank" in line]
    line, = lines
    prefix = re.match(r"\[([^:]+):\d+\] MCW rank (\d+) bound to ", line)
    assert prefix and prefix.groups() == (host, rank), path
    cpus = re.findall(r"socket (\d+)\[core (\d+)\[hwt (\d+)\]\]", line)
    assert len(cpus) == int(threads), path
    return ",".join("/".join(cpu) for cpu in cpus)


KEYS = ("case", "ranks", "threads", "repeat", "rank", "host")
BASE = Path(__file__).resolve().parent


def check(job=None, capture=False, base=BASE):
    with (base / "timings.tsv").open() as f:
        times = list(csv.DictReader(f, delimiter="\t"))
    assert len(times) == 84
    table = base / "affinity.tsv"
    if capture:
        assert job is not None
        with table.open("x") as f:
            writer = csv.writer(f, delimiter="\t", lineterminator="\n")
            writer.writerow([*KEYS, "socket_core_thread"])
            for t in times:
                writer.writerow([*(t[k] for k in KEYS), placement(job, t)])
    with table.open() as f:
        recorded = list(csv.DictReader(f, delimiter="\t"))
    assert len(recorded) == len(times)
    groups = {}
    for t, row in zip(times, recorded):
        case, nr, nt, rep, rank, host = (row[k] for k in KEYS)
        assert all(row[k] == t[k] for k in KEYS)
        if job:
            assert placement(job, t) == row["socket_core_thread"]
        assigned = groups.setdefault((case, nr, nt, rep), set())
        cpus = row["socket_core_thread"].split(",")
        assert len(cpus) == int(nt)
        for cpu in cpus:
            socket, core, _ = cpu.split("/")
            key = (host, socket, core)
            assert key not in assigned
            assigned.add(key)
    assert len(groups) == 36
    for (_, nr, nt, _), assigned in groups.items():
        assert len(assigned) == int(nr) * int(nt)
        assert len({host for host, _, _ in assigned}) == (2 if nr == "4" else 1)
    print("36 MPI launches with distinct assigned cores within each launch")


if __name__ == "__main__":
    check()
