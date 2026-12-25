"""Recheck both retry failures, their fixes and the retained dual-language cuts."""
import csv
from itertools import product
from pathlib import Path
import re

here = Path(__file__).resolve().parent


def read(relative, sep="\t"):
    with (here/relative).open() as f:
        return list(csv.DictReader(f, delimiter=sep))


def samples(path):
    with (here/path).open() as f:
        return list(csv.reader(f))


def check_outputs(style):
    def values(stage, file):
        return samples(f"{stage}/{style}/{file}.csv")

    data = ("copy_numbers_time", "observables_time")
    counts, obs = [values("bridge", name)[1:] for name in data]
    assert [r[3] for r in counts[6:9]] == ["0", "0", "1"]
    assert [r[-1] for r in obs[6:9]] == ["4", "5", "6"]
    # The first correction keeps the site state. The second also
    # preserves the switched monomer pose, giving the same later bond.
    earlier = values("review", data[0])[1:]
    later = values("replay", data[0])[1:]
    assert earlier[:8] == later[:8] and later[7][3] == "1"
    assert earlier[8][-1] == earlier[9][2] == "0"
    assert later[8][-1] == later[9][2] == "1"
    for case, step in (("initial", 1), ("later", 5)):
        for i, file in enumerate(data):
            raw = case + "_" + file
            cpp = values("replay", raw)
            assert cpp == values("review", raw)
            expected = values("replay", file)[step+i:]
            if not i:
                assert cpp[0] == values("replay", file)[0]
                cpp = cpp[1:]
            assert cpp in (expected, expected + expected[-1:])


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    for path, n in (("346816",24), ("346826",25), ("346831",814), ("346832",704),
                    ("replay/346837",25)):
        log = (here/(path+".log.txt")).read_text()
        assert log.rstrip().endswith("exit=0")
        assert sum(map(int, re.findall(r"^test result: ok\. (\d+) passed;", log, re.M))) == n
    failed = (here/"before/346824.log.txt").read_text()
    assert "failed: step 8" in failed and "24 passed; 1 failed" in failed
    for style in ("compact","full"):
        check_outputs(style)
    for stage in ("bridge","review","replay"):
        assert (here/stage/"compact.tsv").read_bytes() == (here/stage/"full.tsv").read_bytes()
    prior, motion, final = [read(stage+"/compact.tsv") for stage in ("bridge","review","replay")]
    assert len(prior) == 77 and prior == motion[:77]
    grid = list(product(("box","sphere"), ("held","active"), "012", "UP", ("123","17","7","83")))
    fields = "shape mode order gate seed".split()
    assert [tuple(r[k] for k in fields) for r in final] == grid and len(final) == len(motion)
    for old, r in zip(motion,final):
        assert r["native"] == "5" and r["serial"] == "4"
        assert all(r[k] == "ok" for k in ("from_cpp","initial","later"))
        assert all(re.fullmatch("[0-9a-f]{64}",r[k]) for k in ("counts","labels","xyz","rng"))
        if old != r:
            assert [r[k] for k in ("shape","mode","gate","seed")] == ["sphere","active","P","17"]
            assert old["initial"] == old["later"] == "copy_numbers_time.dat"
            assert old["trace"] == "."*10 and r["trace"] == "."*8+"EP"
    assert sum(x != y for x,y in zip(motion,final)) == 3
    print("shape","mode","cases","native","serial","imports","returns","D_to_P","E_to_P","old_to_P",sep="\t")
    for shape, mode in product(("box","sphere"),("held","active")):
        group = [r for r in final if (r["shape"],r["mode"]) == (shape,mode)]
        n = len(group)
        assert n == 24
        sums = [sum(int(r[k]) for r in group) for k in ("native","serial")]
        traces = [r["trace"] for r in group]
        paths = [sum(any(k+"P" in trace for k in keys) for trace in traces) for keys in ("D","E","BC")]
        print(shape,mode,n,*sums,n,2*n,*paths,sep="\t")
