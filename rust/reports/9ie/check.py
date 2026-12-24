"""Compare all per-case evidence before and after the first-step repair."""
from itertools import product
import csv
from pathlib import Path
import re

base = Path(__file__).resolve().parent
if not __debug__:
    raise SystemExit("enable assertions")


def read(path):
    with (base / (path + ".tsv")).open() as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    table = {(r["order"], r["mode"], int(r["seed"])): r for r in rows}
    assert len(table) == len(rows) == 72
    assert set(table) == set(product(("DacAC", "aDcAC", "aADcC", "aAcCD", "CDAca", "cCDAa"),
                                    ("free", "A", "C"), (1, 17, 123, 832)))
    return table


old, new = read("original"), read("repaired")
seen = {}
print("cut\trows\told_imports\tnew_imports\treturns\tstale_step_one\tstrict")
for t in (1, 3):
    rows = original = strict = 0
    for key, r in new.items():
        order, mode, seed = key
        assert int(r["cut"]) == (1 if seed in (1, 832) else 3)
        if int(r["cut"]) != t:
            continue
        assert r["stock"] == r["returned"] == r["read"] == "0"
        fields = ("counts obs final rng frames from_cpp back_counts back_obs back_final back_rng").split()
        assert all(r[k] == "1" for k in fields)
        assert r["stale"] == "1" and re.fullmatch("[0-9a-f]{64}", r["restart_sha256"])
        assert seen.setdefault((mode, seed), (r["A"], r["C"])) == (r["A"], r["C"])
        for name in ("A", "C"):
            assert re.fullmatch("0+1*", r[name]) and len(r[name]) == 11
        if mode != "free":
            assert r[mode] == "00" + "1"*9
        before = old[key]
        assert before["read"] == str(int(t == 1)) and before["from_cpp"] == str(int(t == 3))
        delta = {k for k in r if before[k] != r[k]}
        assert delta == ({"read", "from_cpp"} if t == 1 else set())
        rows += 1
        original += int(before["from_cpp"])
        strict += int(r["stale"] == "-")
    print(t, rows, original, rows, rows, rows-strict, strict, sep="\t")
