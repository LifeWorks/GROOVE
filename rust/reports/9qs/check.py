"""Reconstruct all domain population balances and check per-layout component equality."""
from itertools import product
from pathlib import Path
from runpy import run_path

BASE = Path(__file__).resolve().parent
common = run_path(str(BASE.parent/"9qm/check.py"))
read, key = common["read"], common["key"]
WIDTH = dict(empty=3, birth=4, replace=5, state=6, shared=7)
PARTS = {"home": (1, 1), "one": (1, 1), "four": (4, 1), "tail": (2, 2)}
FIELDS = "domains changes counts histogram observables cif transitions".split()


def main():
    cases = [f"{mode}_{shape}" for mode, shape in product(WIDTH, ("box", "sphere"))]
    origins = list(product(cases, (1, 4), ("native", "text")))
    runs = read(BASE, "population_origins")
    details = read(BASE, "population_cuts")
    assert list(map(key, runs)) == [(*k, p) for k in origins for p in PARTS]
    stream = iter(details)
    ref, data = {}, {}
    for row in runs:
        case, cut, fmt, label = key(row)
        origin = (case, cut, fmt)
        begin, end = 5 if label == "tail" else cut, cut if label == "home" else 10
        assert (int(row["start"]), int(row["end"])) == (begin, end)
        assert (int(row["ranks"]), int(row["threads"])) == PARTS[label]
        width = WIDTH[case.split("_")[0]]
        assert int(row["points"]) == (0 if label == "tail" else (1+width)*int(row["live"]))
        assert 0 <= float(row["error"]) <= 5.01e-7
        for t in range(begin + int(label != "home"), end+1):
            r = next(stream)
            assert (r["case"], r["label"], int(r["step"])) == (case, f"{fmt}-{cut}-{label}", t)
            values = tuple(r[k] for k in list(r)[3:])
            assert ref.setdefault((origin, t), values) == values
            issued, n, born, lost, links, bound, changed, kept = map(int, values[1:-1])
            assert 0 <= changed <= n <= issued and 0 <= bound <= min(n, links*2)
            if t == cut:
                assert (born, lost) == (0, 0)
            else:
                last = ref[origin, t-1]
                assert int(last[1])+born == issued and int(last[2])+born-lost == n
        assert [int(row[k]) for k in ("issued", "live")] == list(map(int, ref[origin, cut][1:3]))
        assert sum(int(ref[origin, t][2]) for t in range(begin, end+1)) == int(row["members"])
        if label == "one":
            data[origin] = row
        elif label != "home":
            assert all(row[f] == data[origin][f] for f in (["cif"] if label == "tail" else FIELDS))
    assert next(stream, None) is None
    print("case\tcut\tissued\tlive\tcreated\tremoved\tfinal\tformat_differences")
    for case, cut in product(cases, (1, 4)):
        a, b = [(case, cut, fmt) for fmt in ("native", "text")]
        assert ref[a, cut][:-1] == ref[b, cut][:-1]
        diffs = [k for k in FIELDS if data[a][k] != data[b][k]]
        totals = [sum(int(ref[a, t][i]) for t in range(cut+1, 11)) for i in (3, 4)]
        print(case, cut, *ref[a, cut][1:3], *totals, ref[a, 10][2], ",".join(diffs) or "-", sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main()
