"""Cross-check pending ranges, every recorded contact digest and the merged output channels."""
from itertools import product
from pathlib import Path
from runpy import run_path

BASE = Path(__file__).resolve().parent
read = run_path(str(BASE.parent/"9qm/check.py"))["read"]
MODES = ("plain", "contact", "disabled", "dynamic")
PARTS = dict(home=(1, 1), one=(1, 1), four=(4, 1), staged=(4, 1), tail=(2, 2))
TOTALS = "added retries births deaths switches bonds breaks history sourced".split()


def key(r):
    return r["case"], int(r["cut"]), r["mode"], int(r["seed"]), r["part"]


def verify(geometry):
    runs = read(BASE, geometry)
    records = read(BASE, geometry+"_saved")
    origins = [(*base, mode, seed) for base in product(MODES, (1, 4))
               for mode in (("native", "text") if base == ("plain", 1) or base[0] == "dynamic" else ("native",))
               for seed in (17, 832)]
    assert [key(r) for r in runs] == [(*o, part) for o in origins for part in PARTS]
    stream = iter(records)
    earlier, writer, direct = {}, {}, {}
    for r in runs:
        k = key(r)
        name, cut, fmt, seed, part = k
        origin = k[:-1]
        start, end = (5 if part == "tail" else cut), (cut if part == "home" else 10)
        assert (int(r["start"]), int(r["end"])) == (start, end)
        assert (int(r["ranks"]), int(r["threads"])) == PARTS[part]
        assert int(r["added"]) == (0 if part in ("home", "tail") else (31 if cut == 1 else 12))
        if part == "one":
            direct[origin] = r
        elif part in ("staged", "four"):
            assert all(direct[origin][f] == r[f] for f in TOTALS+["domains","counts","observations","changes"])
        histories = 0
        for t in range(start+int(part != "home"), end+1):
            s = next(stream)
            assert key(s) == k and t == int(s["step"])
            assert 0 <= int(s["live"]) <= int(s["issued"])
            ranges = [int(s[f]) for f in ("batch1", "batch2") if s[f] != "-"]
            if part == "home":
                assert len(ranges) == int(cut == 4)
                earlier[origin] = ranges+[int(s["issued"])]
                if cut == 1:
                    earlier[origin].append(int(s["issued"])+19)
            else:
                assert ranges == earlier[origin]
                assert ranges[0]+19 <= ranges[1] and ranges[1]+12 <= int(s["issued"])
            fields = tuple(s[f] for f in ("writer", "history", "contacts", "digest", "live", "issued"))
            assert writer.setdefault((origin, t), fields) == fields
            histories += int(s["contacts"])
        assert histories == int(r["history"])
    assert next(stream, None) is None
    for name in MODES:
        group = [row for row in runs if row["case"] == name]
        one = [r for r in group if r["part"] == "one"]
        print(geometry, name, len(group), sum(int(r["end"])-int(r["start"])+1 for r in group),
              *(sum(int(r[col]) for r in one) for col in TOTALS), sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    print("geometry", "case", "segments", "frames", *TOTALS, sep="\t")
    for name in ("box", "sphere"):
        verify(name)
