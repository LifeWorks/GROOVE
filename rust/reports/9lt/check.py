"""Count worker segments only after checking their recorded digests."""
import csv
import itertools
from pathlib import Path

ROOT = Path(__file__).resolve().parent
LAYOUTS = dict(serial="010", mpi="210", local="411", hybrid="221", rayon="040", threaded="141")


def schedule(plane):
    cut, n = (1, 2) if plane else (3, 3)
    yield "parent", "serial", 1, 0, "-"
    yield "origin", "mpi", 1, 0, "parent"
    yield "hold", "serial", 1, 1, "-"
    yield "first", "rayon", 1, 1, "hold"
    if not plane:
        yield "middle", "serial", cut, 1, "-"
        yield "between", "hybrid", cut, 1, "middle"
    yield "ready", "serial", cut, n, "-"
    yield "edited", "local", cut, n, "ready"
    yield "direct", "serial", 10, n, "-"
    for engine in ("rayon", "mpi", "local", "hybrid"):
        yield "full_"+engine, engine, 10, n, "direct"
    yield "split", "serial", 5, n, "-"
    yield "cut", "hybrid", 5, n, "split"
    yield "tail", "serial", 10, n, "-"
    yield "tail_threaded", "threaded", 10, n, "tail"
    yield "tail_local", "local", 10, n, "tail"
    yield "imported", "serial", 10, n, "-"
    yield "return", "hybrid", 10, n, "imported"


def verify(table):
    plane = table == "plane"
    expected = set(itertools.product(("partners",), ("cross", "close"), ("BI-AO",),
                                     ("123", "17", "832"), ("slow", "stop")))
    if plane:
        expected = {(a, b, c, d, "slow" if d == "123" else "stop")
                    for a, b, c, d in itertools.product(("syn", "alt"), ("dual", "contest", "adapter"),
                                                       ("distinct", "bond"), ("123", "17"))}
    starts, compared = {}, 0
    with (ROOT / (table + ".tsv")).open() as f:
        for row in csv.DictReader(f, delimiter="\t"):
            key = tuple(row[k] for k in ("first", "case", "label", "seed", "mode"))
            run = starts.setdefault(key, {})
            assert row["part"] not in run
            run[row["part"]] = row
    assert set(starts) == expected
    plan = list(schedule(plane))
    for run in starts.values():
        assert set(run) == {part for part, *_ in plan}
        for part, engine, step, changes, ref in plan:
            row = run[part]
            assert (row["engine"], int(row["step"]), int(row["changes"]), row["reference"]) == (
                engine, step, changes, ref)
            assert row["ranks"] + row["threads"] + row["local"] == LAYOUTS[engine]
            assert int(row["files"]) > 0
            assert len(row["full_sha256"]) == len(row["restart_sha256"]) == 64
            if ref != "-":
                assert all(row[k] == run[ref][k] for k in ("files", "full_sha256", "restart_sha256"))
                compared += 1
        assert run["direct"]["restart_sha256"] == run["tail"]["restart_sha256"]
    print(table, len(starts), len(plan) * len(starts), compared, len(starts), sep="\t")


if __name__ == "__main__":
    print("suite\tstarts\tsegments\tmatched_trees\tdirect_split")
    for name in ("plane", "passages"):
        verify(name)
