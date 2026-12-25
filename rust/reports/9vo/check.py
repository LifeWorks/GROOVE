"""Verify the 9vk–9vo tables without relying on the PBS scratch tree."""
from collections import Counter
import csv
from itertools import product
from pathlib import Path

root = Path(__file__).resolve().parent.parent


def table(name, fields):
    with (root/(name+".tsv")).open() as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    result = {tuple(r[k] for k in fields.split()): r for r in rows}
    assert len(result) == len(rows) and all(None not in r.values() for r in rows)
    return result


for stage, exits in (("9vj", "00"), ("9vk", "1"), ("9vk/fixed", "1"),
                     ("9vk/recheck", "0"), ("9vl", "011"), ("9vm", "00"),
                     ("9vn", "0"), ("9vo", "0")):
    receipts = table(stage+"/receipts", "job")
    assert receipts.keys() == table(stage+"/queue", "job").keys()
    assert "".join(r["exit"] for r in receipts.values() if r["state"] == "F") == exits

modes = ("same", "near", "remote", "far", "two", "close_two", "competition")
layouts = ("cut", "one", "four", "two", "free", "switch", "many", "tail", "busy", "hybrid")
tracks = table("9vk/recheck/segments", "mode seed stage")
assert tracks.keys() == set(product(modes, ("1", "123"), layouts))
total = Counter()
for mode, seed in product(modes, ("1", "123")):
    paths = [tracks[mode,seed,s] for s in layouts]
    assert len({r["serial"] for r in paths}) == 1
    n = 4 if mode in ("near", "remote", "close_two") else 0
    assert all(int(r["refusals"]) == n for r in paths)
    total["refusals"] += n
    for r in paths:
        length = int(r["end"])-int(r["start"])+1
        assert len(r["axial"]) == length
        total["frames"] += length
        if mode in ("near", "remote", "far"):
            assert set(r["axial"]) == {"0"}
    for i in (1,4,7):
        for field in ("start", "end", "formed", "released", "axial", "domains", "counts"):
            assert len({p[field] for p in paths[i:i+3]}) == 1
        assert {int(p["ranks"]) for p in paths[i:i+3]} == {1,2,4}
        for k in ("formed", "released"):
            total[k] += int(paths[i][k])
    assert paths[4]["axial"][-1] == "0"
    total["cross"] += int(paths[2]["cross"])
assert total == dict(frames=560, refusals=24, formed=18, released=13, cross=12)
assert any(r["mode"]=="close_two" and int(r["cross"]) and "2" in r["axial"] for r in tracks.values())
print("140 segments, 560 frames, 24 explicit refusals, 18 associations, 13 releases")

bad = {}
for layout, expected in (("axial", (18,12,14)), ("axial_bulk", (8,22,20)), ("bulk_axial", (14,18,16))):
    rows = table("9vl/"+layout, "case seed order")
    assert rows.keys() == set(product(("history", "release"),
        ("1","2","3","4","7","11","19","123"), ("rate-first","add-first")))
    refused = bonded = returned = 0
    for key, row in rows.items():
        if row["result"] == "overlap":
            assert float(row["distance"]) < 2 and row["bonds"] == "-"
            refused += 1
            continue
        assert row["result"] == "continued" and float(row["distance"]) >= 2
        assert all(row[k] == "1" for k in ("native","in_counts","in_xyz","in_rng"))
        bonded += int(row["bonds"]) > 0
        if all(row[k] == "1" for k in ("out_counts","out_xyz","out_rng")):
            returned += 1
        else:
            assert layout != "axial"
            bad[("C" if layout=="axial_bulk" else "D", "-".join(key))] = row
    assert (refused, bonded, returned) == expected
    print(layout, refused, "pre-activation conflicts,", bonded, "bonded,", returned, "exact returns")
frames = table("9vn/frames", "track case iteration")
single = table("9vn/replay", "track case iteration")
assert len(bad) == 6 and frames.keys() == single.keys() == {
    (track,name,str(t)) for track,name in bad for t in range(4,11)}
for track, name in bad:
    first = 10 if track == "D" else 6 if name.startswith("history") else 7
    for t in range(4,11):
        row, check = [tab[track,name,str(t)] for tab in (frames,single)]
        assert (float(row["free_nm"]) < 2) == (t == first)
        if t < first:
            assert row["same"] == check["vs_cpp"] == check["vs_rust"] == "111"
        elif t == first:
            assert row["same"] == check["vs_cpp"] == "101" and check["vs_rust"] == "111"
            assert float(check["free_nm"]) >= 2
            assert check["free_nm"] == frames[track,name,str(t-1)]["free_nm"]
        elif t == first+1:
            assert check["vs_rust"] == "overlap"
        else:
            assert check["vs_cpp"] == "111" and check["vs_rust"] != "111"
assert Counter(r["vs_rust"] for r in single.values()) == {"111":28,"overlap":4,"100":4,"000":6}
print("42 single steps, 6 first conflicts, 4 rejected parents, 10 later stock matches")
