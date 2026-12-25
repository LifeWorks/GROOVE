"""Audit the published 9lk compact results without a cluster."""
import csv
import hashlib
from pathlib import Path

root = Path(__file__).resolve().parent


def read(name):
    with (root / name).open() as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def verify():
    rows = read("domain_passages.tsv")
    moves = read("transfers.tsv")
    keys = {(r["case"], r["run"]): r for r in rows}
    assert len(keys) == len(rows) == 33
    first = read("first/domain_passages.tsv")
    assert len(first) == 2 and first == rows[:2]
    assert read("first/transfers.tsv") == moves[:sum(int(r["moved"]) for r in first)]
    assert sum(int(r["moved"]) for r in rows) == len(moves)
    for name in ("cross", "close", "seam"):
        tests = {label: r for (case, label), r in keys.items() if case == name}
        for r in tests.values():
            series = [(int(m["step"]), int(m["id"]), int(m["before"]), int(m["after"]))
                      for m in moves if (m["case"], m["run"]) == (name, r["run"])]
            assert len(series) == len({(t, i) for t, i, _, _ in series}) == int(r["moved"])
            assert series == sorted(series)
            for t, i, src, dst in series:
                assert int(r["start"]) < t <= int(r["end"]) and r["edits"] != "stop"
                assert i in (1, 2, 4, 5) and {src, dst} == ({1, 5} if i in (1, 5) else {2, 4})
            data = "".join("%d\t%d\t%d\t%d\n" % m for m in series)
            assert r["transfers"] == hashlib.sha256(data.encode()).hexdigest()
            assert r["writer"] == r["history"]
        for left, right in (("one", "four"), ("held", "held_many"), ("active", "advanced"),
                            ("dense", "sparse")):
            keys_to_test = ("changes", "transfers", "complexes") if left == "dense" else (
                "domains", "changes", "counts", "histogram", "observables",
                "cif", "transitions", "complexes", "transfers", "writer")
            for k in keys_to_test:
                assert tests[left][k] == tests[right][k]
        assert tests["tail"]["cif"] == tests["advanced"]["cif"]
        if name != "cross":
            assert tests["four"]["associations"] == tests["active"]["releases"] == "2"
        if name == "seam":
            assert tests["four"]["cross"] == "2"
    print("runs\tmulti_rank\tassociations\tcross\treleases\tmigrated\tlinked\ttransfers")
    print(len(rows), sum(int(r["ranks"]) > 1 for r in rows),
          *(sum(int(r[k]) for r in rows)
            for k in ("associations", "cross", "releases", "migrated", "migrated_linked", "moved")),
          sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    verify()
