"""Compare both rate schedules and the failed prefixes to the final controls."""
import csv
from hashlib import sha256
from itertools import product
from pathlib import Path
import re

here = Path(__file__).resolve().parent


def read(path):
    with (here/path).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def tests(stage, job, n):
    log = (here.parent/stage/f"{job}.log.txt").read_text()
    assert log.rstrip().endswith("exit=0")
    assert sum(map(int, re.findall(r"^test result: ok\. (\d+) passed;", log, re.M))) == n


def controls(edit, first):
    rows = read(f"review/{edit}.tsv")
    for folder, count, error in [
            ("", 0, "observables_time.dat"),
            ("review/", 1, "overlapping free sites"),
            ("order/", 19, "clat outside box"),
            ("bridge/", 58, None)]:
        path = "../9ld/" + folder
        before = read(path + edit + ".tsv")
        assert len(before) == count
        receipt, = [r for r in read(path+"receipts.tsv") if r["test"] == edit]
        assert int(receipt["exit"]) == int(error is not None)
        if error:
            logfile = {"": receipt["job"], "review/": edit, "order/": edit+"/parent"}[folder]
            assert error in (here/(path+logfile+".log.txt")).read_text()
        for old, new in zip(before, rows):
            if not error and new["name"] == "switch":
                assert old["incoming"] == "import"
                old["incoming"] = "ok"
            assert all(new[key] == value for key, value in old.items())

    names = {
        9: ["fast-" + mode for mode in ("mem", "memcycle", "pair", "paircycle")],
        16: [size + "_" + mode for size, mode in product(("small", "large"),
             ("plane_held", "plane_cycle", "arm1_held", "arm2_cycle", "arm3_held",
              "chain_held", "chain_cycle", "survive"))],
        19: ["switch", "ordinary", "plane", "release", "survive", "side", "arm1", "arm2", "arm3"],
    }
    keys = [(str(v), name, seed) for v, group in names.items()
            for name, seed in product(group, ("123", "17"))]
    assert [(r["version"], r["name"], r["seed"]) for r in rows] == keys
    for seed in ("123", "17"):
        log = f"{edit}/switch-{seed}.log.txt"
        assert "invalid assembly encounter sites" in (here/"../9ld/bridge"/log).read_text()
        assert "iteration 10, 4 particles" in (here/"review"/log).read_text()
    for r in rows:
        v, name, seed = (r[k] for k in ("version", "name", "seed"))
        assert r["edit"] == edit and r["native"] == r["serial"] == "4"
        assert r["first"] == r["later"] == r["incoming"] == "ok"
        assert all(re.fullmatch("[0-9a-f]{64}", r[k]) for k in "counts labels xyz last rng centers".split())
        assert r["parent"] == r["cut"] == r["final"] == v
        lifted = v == "16" and seed == "17" and ("_chain_" in name or name.endswith("_survive"))
        assert r["floor_lift_nm"] == ("5.188" if lifted else "0.000")
        retained = (v == "19" and name in ("ordinary", "survive") or
                    v == "16" and (name.endswith("_survive") or "_chain_" in name and seed == "123"))
        assert r["middle"] == r["active"] == ("49" if edit == "slow" and retained else v)
    for version in names:
        selected = [r for r in rows if r["version"] == str(version)]
        print(edit, version, len(selected), sum(r["middle"] == "49" for r in selected),
              sum(float(r["floor_lift_nm"]) > 0 for r in selected),
              sum(int(r["native"]) for r in selected), sum(int(r["serial"]) for r in selected),
              len(selected), 2*len(selected), sep="\t")
    if first:
        assert [r["centers"] for r in rows] == [r["centers"] for r in first]
    return rows


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    bad = (here/"../9lc/346835.log.txt").read_text()
    assert "inconsistent assembly event bins" in bad and "2 passed; 1 failed" in bad
    for stage, runs in [("9lc", [(346841, 3), (346843, 817), (346844, 707)]),
                        ("9le", [(346856, 4), (346860, 818), (346861, 708), (346862, 27)])]:
        for job, n in runs:
            tests(stage, job, n)
    for ext, digest in [("bin", "0fab0cd0a97db3bc73a4080f026eaf79717ddec944a5ff83dd4dfdc3f3b5d0e0"),
                        ("txt", "2d089d5cfbcc865f2c4264d73e990d014673b04697ccecaeea134cb5043642f5")]:
        path = here/"../../tests/fixtures/state_plane"/("converted-1." + ext)
        assert sha256(path.read_bytes()).hexdigest() == digest
    print("edit", "layout", "cases", "retained", "lifted", "native", "serial", "imports", "returns", sep="\t")
    slow = controls("slow", None)
    stop = controls("stop", slow)
    for a, b in zip(slow, stop):
        assert all(a[k] == b[k] for k in "counts labels xyz last rng centers".split())
