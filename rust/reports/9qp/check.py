"""Check the complete path from the original cut, independently of the MPI driver."""
from collections import Counter
from itertools import product
from pathlib import Path
from runpy import run_path

BASE = Path(__file__).resolve().parent
common = run_path(str(BASE.parent/"9qm/check.py"))
read, key, verify = [common[k] for k in ("read", "key", "verify")]
LABEL = {("U", "0", "0", "0"): "U", ("P", "1", "0", "0"): "P",
         ("Q", "0", "0", "1"): "direct", ("Q", "1", "1", "0"): "via"}
NEXT = {"U": ("P", "direct"), "P": ("via",), "via": (), "direct": ()}


def main():
    seeds = {r["seed"]: r for r in read(BASE.parent/"9qo", "seeds") if r["selected"] == "1"}
    assert Counter(r["step4"] for r in seeds.values()) == dict.fromkeys(NEXT, 6)
    origins = list(product(seeds, (1, 4), ("stock",)))
    parts, _, _ = verify(BASE, origins)
    paths = read(BASE, "stock_paths")
    steps = read(BASE, "origin_steps")
    assert [(key(r), r["step"]) for r in paths] == [(key(r), r["step"]) for r in steps]
    event, last, expected = Counter(), {}, {}
    for r in paths:
        k = key(r)
        seed, cut, mode, part = k
        t = int(r["step"])
        now = LABEL[tuple(r[f] for f in ("state", "pip2P", "otherP", "shortcut"))]
        if part == "one":
            expected[seed, cut, t] = now
        assert expected[seed, cut, t] == now
        prev = last.get(k, now)
        if t == cut:
            assert now == seeds[seed][f"step{cut}"]
        elif prev != now:
            assert now in NEXT[prev]
            if part == "one":
                event[cut, prev, now] += 1
        last[k] = now
    print("cut\torigins\tsegments\tframes\tU_P\tU_direct\tP_via\tU\tP\tdirect\tvia")
    for cut in (1, 4):
        final = Counter(last[seed, cut, "stock", "one"] for seed in seeds)
        print(cut, len(seeds), sum(key(r)[1] == cut for r in parts), sum(key(r)[1] == cut for r in paths),
              *(event[cut, a, b] for a in NEXT for b in NEXT[a]), *(final[label] for label in NEXT), sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main()
