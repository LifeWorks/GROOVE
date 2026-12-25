"""Compare both reference runs and keep the stock decision separate."""
import csv
from collections import Counter
from pathlib import Path

root = Path(__file__).resolve().parent


def key(r):
    return tuple(r[k] for k in ("order", "seed", "target"))


def read(name, kind):
    with (root/f"{name}_{kind}.tsv").open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def check(name):
    records, cuts, gaps = (read(name, kind) for kind in ("anchors", "counters", "gaps"))
    assert len(records) == len(cuts) == 54 and len(gaps) == 594
    assert len(set(map(key, records))) == 54
    stock = read("stock", "anchors")
    failed, tilted, conflicts = set(), set(), set()
    for i, (row, cut, baseline) in enumerate(zip(records, cuts, stock)):
        assert key(row) == key(cut) == key(baseline)
        for k in row:
            if k not in ("incoming", "return2") and not k.startswith("stock_"):
                assert row[k] == baseline[k], (key(row), k)
        if row["incoming"].startswith("exit-"):
            failed.add(key(row))
            assert cut["saved"] == cut["layout"] == "-"
        else:
            assert cut["saved"] == "ok"
            assert cut["layout"] == ("51" if int(cut["cpp_mixed"]) else "19")
        if float(row["stock_tilt"]) > 0:
            tilted.add(key(row))
        assert row["incoming"] == cut["incoming"]
        for t, snapshot in enumerate(gaps[11*i:11*i+11]):
            assert key(snapshot) == key(row) and int(snapshot["step"]) == t
            assert not (int(snapshot["rust_free"]) and float(snapshot["rust_side"]) < 1)
            if int(snapshot["cpp_free"]) and float(snapshot["cpp_side"]) < 1:
                assert t == 1 and snapshot["cpp_P"] == snapshot["rust_U"] == "1"
                assert snapshot["identical"] == "0"
                conflicts.add(key(row))
            if t == 2:
                for tag in ("cpp", "rust"):
                    for field in ("bulk", "mixed", "plane"):
                        assert snapshot[tag+"_"+field] == cut[tag+"_"+field]
    assert tilted == failed and len(conflicts) == 18
    if name == "preferred":
        assert not failed
        for field in ("incoming", "return2", "stock_xyz", "stock_obs", "stock_counts", "stock_rng"):
            ok = "ok" if field in ("incoming", "return2") else "10" if field == "stock_rng" else "1"
            assert {key(r) for r in records if r[field] != ok} == conflicts, field
    else:
        with (root.parent/"9nq/slow.tsv").open() as f:
            prior = list(csv.DictReader(f, delimiter="\t"))
        fixed = {key(r) for r, old in zip(records, prior) if r["incoming"] != old["incoming"]}
        assert fixed == {key(c) for c in cuts if c["layout"] == "51"}
    layouts = Counter(r["layout"] for r in cuts)
    print(name, len(conflicts), len(tilted), layouts["19"], layouts["51"],
          sum(int(c["cpp_mixed"]) for c in cuts),
          *(sum(r[k] == "ok" for r in records) for k in ("incoming", "return2")),
          sum(int(r["stock_xyz"]) for r in records), sum(int(r["stock_rng"]) for r in records), sep="\t")


if __name__ == "__main__":
    prior = root.parent/"9nr/review"
    assert (prior/"slow.tsv").read_bytes() == (root/"stock_anchors.tsv").read_bytes()
    for name in ("stock", "preferred"):
        assert (prior/"slow_events.tsv").read_bytes() == (root/f"{name}_anchor_events.tsv").read_bytes()
    print("reference conflicts tilted v19 v51 cpp_mixed imports returns xyz rng".replace(" ", "\t"))
    for name in ("stock", "preferred"):
        check(name)
