"""Audit the complete and resumed transfer lists from the two original cuts."""
from collections import defaultdict
from itertools import product
from pathlib import Path
from runpy import run_path

BASE = Path(__file__).resolve().parent
common = run_path(str(BASE.parent/"9qm/check.py"))
read = common["read"]
CASES = ("cross", "close", "seam")
PARTS = {"one": (1, 1), "four": (4, 1), "staged": (4, 1), "tail": (2, 2)}
EDITS = ("stop", "stop+open+release")
FIELDS = common["FIELDS"]+["transfers"]


def key(r):
    return r["case"], int(r["cut"]), r["mode"], r["edit"], r["part"]


def main():
    runs = read(BASE, "passage_origins")
    origins = list(product(CASES, (1, 4), ("native", "text")))
    plan = [("-", "home"), *product(EDITS, PARTS)]
    assert list(map(key, runs)) == [(*o, *step) for o in origins for step in plan]
    events = defaultdict(list)
    for r in read(BASE, "origin_transfers"):
        k = key(r)
        t, i, before, after = (int(r[f]) for f in ("step", "id", "before", "after"))
        assert i in (1, 2, 4, 5) and {before, after} == ({1, 5} if i in (1, 5) else {2, 4})
        assert k[-2] == EDITS[1] and (5 if k[-1] == "tail" else k[1]) < t <= 10
        events[k].append((t, i, before, after))
    assert set(events) <= set(map(key, runs))
    direct, writers = {}, {}
    for r in runs:
        k = key(r)
        name, cut, mode, edit, part = k
        assert (int(r["ranks"]), int(r["threads"])) == PARTS.get(part, (1, 1))
        assert 0 <= float(r["error"]) <= 5.01e-7
        start, end = 5 if part == "tail" else cut, cut if part == "home" else 10
        assert (int(r["start"]), int(r["end"])) == (start, end)
        assert writers.setdefault((name, edit), r["writer"]) == r["writer"]
        assert int(r["passages"]) == len(events[k])
        state = {}
        seen = set()
        for t, i, before, after in events[k]:
            assert (t, i) not in seen and state.get(i, before) == before
            state[i] = after
            seen.add((t, i))
        if part == "home":
            assert not events[k]
            continue
        one = (*k[:-1], "one")
        assert events[k] == [row for row in events[one] if row[0] > start]
        if part == "one":
            direct[k[:-1]] = r
        else:
            original = direct[k[:-1]]
            assert all(original[f] == r[f] for f in (["cif"] if part == "tail" else FIELDS))
    print("case\tcut\tedit\ttransfers\treleases\tformations\tformat_differences")
    for name, cut, edit in product(CASES, (1, 4), EDITS):
        a, b = [direct[name, cut, mode, edit] for mode in ("native", "text")]
        diffs = [k for k in FIELDS if a[k] != b[k]]
        print(name, cut, edit, a["passages"], a["releases"], a["associations"],
              ",".join(diffs) or "-", sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main()
