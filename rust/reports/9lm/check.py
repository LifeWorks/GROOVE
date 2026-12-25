"""Check the ranks, directional ownership changes and complete event series."""
import csv
from pathlib import Path
import sys


def rows(path):
    with path.open() as f:
        return [list(map(int, row)) for row in list(csv.reader(f, delimiter="\t"))[1:]]


def verify(root):
    owners = rows(root / "owners.tsv")
    events = rows(root / "events.tsv")
    assert [r[:3] for r in owners] == [[n, t, i] for n in (2, 3, 4)
                                       for t in range(1, 4*(n-1)+1) for i in range(n)]
    assert [r[:3] for r in events] == [r[:3] for r in owners if r[1] % 2]
    print("slabs\tsteps\treplies\tempty\tarrivals\tghosts\tsplits\tjoins")
    for n in (2, 3, 4):
        previous = [63]+[0]*(n-1)
        empty = moved = replicas = 0
        for t in range(1, 4*(n-1)+1):
            active = [r[3:] for r in owners if r[:2] == [n, t]]
            sent, molecules, groups, ghosts, arrivals, primary, copies = map(list, zip(*active))
            assert sent == previous and sum(molecules) == 63 and sum(groups) == 62
            assert sum(primary) == 1 and sum(copies) == t % 2
            assert all(count == g+p for count, g, p in zip(molecules, groups, primary))
            empty += sent.count(0)
            moved += sum(arrivals)
            replicas += sum(ghosts)
            previous = molecules
            x = min(t, 4*(n-1)-t)//2
            if t % 2:
                assert [i for i in range(n) if primary[i] or copies[i]] == [x, x+1]
                cuts = [r[3:] for r in events if r[:2] == [n, t]]
                producer, free, nearby, count = map(list, zip(*cuts))
                assert producer == primary
                assert free == nearby == [int(i in (x, x+1)) for i in range(n)]
                assert sum(count) == 63
            else:
                assert primary[x] == 1 and molecules[x] == 63
        assert empty and moved and replicas
        print(n, 4*(n-1), 4*n*(n-1), empty, moved, replicas, 2*(n-1), 2*(n-1), sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    verify(Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parent)
