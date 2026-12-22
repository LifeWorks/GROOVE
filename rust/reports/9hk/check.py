"""Reconcile free and bound parent rates in serial and deterministic parallel modes."""
from hashlib import sha256
from itertools import product
from pathlib import Path
import sys
import measure as m


def verify(root):
    path = m.here/"rates.tsv"
    assert (m.here/"tables.sha256").read_text() == sha256(path.read_bytes()).hexdigest()+"  rates.tsv\n"
    if root:
        assert m.table(root) == path.read_text()
    expected = set(product(m.jobs, ("parent", "bound_parent"), ("1", "2", "17", "123"), ("pause", "mix", "add")))
    rows = m.read(path)
    for r in rows:
        key = tuple(r[k] for k in m.keys)
        expected.remove(key)
        assert int(r["job"]) == m.jobs[key[0]]
        additions = key[3] == "add"
        segments = [int(r[k]) for k in ("segments", "matched", "files", "paired")]
        assert segments == ([29, 16, 501, 279] if additions else [25, 14, 445, 251])
        made = 3 if key[1] == "parent" else 2
        assert (int(r["born3"]), int(r["lost3"])) == (made, 0)
        totals = [int(r[k]) for k in ("born5", "lost5", "born10", "lost10")]
        if key[3] != "mix":
            assert totals == [made, made, made+5, made]
        else:
            b, d, last, lost = totals
            assert made <= b <= made+2 and b <= last <= b+5 and 0 <= d <= b and d <= lost <= last
    total = [sum(int(r[k]) for r in rows) for k in "segments matched files paired born10 lost10".split()]
    assert not expected and total == [1264, 704, 22256, 12496, 352, 154]
    print("48 point histories, 1264 segments, 704 matched worker runs, 12496 paired files, 192 imports")


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) > 2:
        raise SystemExit("check.py [PBS_ROOT]")
    verify(Path(sys.argv[1]) if len(sys.argv)>1 else None)
