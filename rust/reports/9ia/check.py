"""Verify point partner additions across three archived PBS suites."""
from collections import defaultdict
import csv
from itertools import product
from pathlib import Path
import re

root = Path(__file__).resolve().parents[1]
if not __debug__:
    raise SystemExit("enable assertions")


def read(stage, table):
    with (root / stage / (table + ".tsv")).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def group(stage, name, fields, part):
    groups = defaultdict(dict)
    for row in read(stage, name):
        key = tuple(row[k] for k in fields)
        assert row[part] not in groups[key], (stage, key, row[part])
        groups[key][row[part]] = row
        for field, value in row.items():
            if field.endswith("sha256"):
                assert re.fullmatch("[a-f0-9]{64}", value)
    return groups


for stage, failed, size in (("9hz", {"330345", "330346", "330347", "330348", "330353", "330355"}, 12),
                            ("9ia", set(), 2)):
    jobs = read(stage, "queue")
    receipts = read(stage, "receipts")
    assert len(jobs) == len(receipts) == size
    assert len({r["job"] for r in jobs}) == size
    for job, receipt in zip(jobs, receipts):
        assert all(job[k] == receipt[k] for k in ("job", "test", "queue"))
        assert receipt["state"] == "F" and receipt["exit"] == str(int(job["job"] in failed))

modes = ("E", "free", "F", "G")
actions = ("change", "remove")
parts = set(("base parallel pause first held held_many changed active active_many second direct "
             "all split tail").split())
workers = set(("base initial prefix_one stage keep held active release_step direct prefix_two paired "
               "full_local full_hybrid full_rayon later cut tail thread read_base return_base read_active "
               "return_active read_paired return_paired read_cut return_cut").split())
print("table\tsegments\tsnapshots\tshards\tadded_bonds\tadded_events\tcomparisons\tfiles")
for shape in ("box", "sphere"):
    for action in actions:
        name = action + "_" + shape
        groups = group("9hz", name, ("mode", "seed"), "case")
        assert set(groups) == set(product(modes, ("1", "17", "123", "832")))
        frames = shards = added = events = comparisons = 0
        for rows in groups.values():
            assert rows.keys() == parts
            for part, row in rows.items():
                assert row["shape"] == shape and row["action"] == action
                count = int(row["end"]) - int(row["start"]) + 1
                assert count == len(row["trace"])
                frames += count
                assert int(row["shards"]) == max(1, count - 1)*int(row["ranks"])
                shards += int(row["shards"])
                if part in ("active", "direct"):
                    added += int(row["added_bonds"])
                    events += int(row["added_events"])
            for one, many in (("base", "parallel"), ("held", "held_many"),
                              ("active", "active_many"), ("direct", "all")):
                assert all(rows[one][key] == rows[many][key] for key in rows[one]
                           if key.endswith("sha256") or key == "trace")
                comparisons += 1
            for child in ("split", "tail"):
                assert rows["direct"]["trace"].endswith(rows[child]["trace"])
        assert (frames, shards, added, events) == (672, 1264, 6, 6)
        print(name, len(parts)*len(groups), frames, shards, added, events, comparisons, "-", sep="\t")

    keys = ("action", "order", "mode", "seed")
    by_key = {tuple(r[k] for k in keys): r["trace"] for r in read("9hy", "narrow_" + shape)}
    groups = group("9ia", shape, keys, "part")
    assert set(groups) == set(product(actions, ("add", "rate"), modes, ("1", "832")))
    comparisons = files = 0
    for key, rows in groups.items():
        assert rows.keys() == workers
        for row in rows.values():
            assert row["shape"] == shape and row["trace"] == by_key[key]
            files += int(row["files"])
            if row["reference"] != "-":
                ref = rows[row["reference"]]
                assert all(row[k] == ref[k] for k in ("files", "full_sha256", "restart_sha256"))
                comparisons += 1
        assert rows["direct"]["restart_sha256"] == rows["tail"]["restart_sha256"]
    assert (comparisons, files) == (448, 15296)
    print("workers_" + shape, len(workers)*len(groups), "-", "-", "-", "-", comparisons, files, sep="\t")
