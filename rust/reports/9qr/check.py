"""Verify the two edit paths and every saved checkpoint against one owner."""
from itertools import product
from pathlib import Path
from runpy import run_path

BASE = Path(__file__).resolve().parent
common = run_path(str(BASE.parent/"9qm/check.py"))
read, key, fields = [common[k] for k in ("read", "key", "FIELDS")]
cases = ("box", "sphere", "wide_box", "wide_sphere")
parts = {"home": (1, 1), "one": (1, 1), "four": (4, 1), "staged": (4, 1), "tail": (2, 2)}


def main():
    origins = list(product(cases, (1, 4), ("native", "text")))
    runs = read(BASE, "origin_edits")
    cuts = read(BASE, "edit_cuts")
    expected = [(*o, part) for o in origins for part in parts]
    assert list(map(key, runs)) == expected
    saved = [(k, t) for k in expected for t in (
        [k[1]] if k[-1] == "home" else [10] if k[-1] == "tail" else [5, 10])]
    assert [(key(r), int(r["step"])) for r in cuts] == saved
    compare = {}
    for (k, t), r in zip(saved, cuts):
        assert r["writer"] == r["prior"]
        value = tuple(r[f] for f in ("writer", "retained", "bonds", "components"))
        assert compare.setdefault((k[:3], t), value) == value
    direct = {}
    for k, row in zip(expected, runs):
        name, cut, mode, label = k
        home = label == "home"
        start, end = (5 if label == "tail" else cut), (cut if home else 10)
        assert (int(row["start"]), int(row["end"])) == (start, end)
        assert (int(row["ranks"]), int(row["threads"])) == parts[label]
        assert int(row["prefix"]) == ({1: 0, 4: 2}[cut] if home else 4)
        assert int(row["population"]) == ({1: 3, 4: 19}[cut] if home else 31)
        if not home:
            assert int(compare[k[:3], start][2])+int(row["associations"])-int(row["releases"]) == int(compare[k[:3], 10][2])
            one = direct.setdefault(k[:3], row)
            assert all(row[f] == one[f] for f in (["cif"] if label == "tail" else fields))
    print("case\tcut\tsegments\tframes\tprior_bonds\tprior_history\tfinal_bonds\tformat_differences")
    for name, cut in product(cases, (1, 4)):
        a, b = [(name, cut, mode) for mode in ("native", "text")]
        rows = [r for r in runs if key(r)[:2] == a[:2]]
        assert compare[a, cut][:3] == compare[b, cut][:3]
        diff = ",".join(f for f in fields if direct[a][f] != direct[b][f])
        print(name, cut, len(rows), sum(int(r["end"])-int(r["start"])+1 for r in rows),
              compare[a, cut][2], compare[a, cut][1], compare[a, 10][2], diff or "-", sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main()
