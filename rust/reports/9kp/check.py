"""Independently check every step-1…9 leg and the earlier failures."""
from collections import Counter
from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]/"9ko"))
from check import rows, equal, tolerance


def early(phase, expected):
    data = rows("9kp/imports",phase)
    assert [(r["case"],int(r["cut"])) for r in data] == [k for k in expected if k[1] <= 3]
    failed = set()
    for r in data:
        if r["exit"] == "0":
            assert r["diagnostic"] == "-"
        else:
            assert r["exit"] == "1" and r["diagnostic"] == "nerdss-rs: invalid assembly encounter sites"
            failed.add((r["case"],int(r["cut"])))
    return failed


def main():
    if not __debug__:
        raise SystemExit("enable assertions")
    equal("9ko","9kp/review","wall wall_steps wall_centers groups group_steps")
    names = [r["name"] for r in rows("9ko","wall")]
    expected = [(n,t) for n in names for t in range(1,10)]
    assert len(set(expected)) == 1728
    steps = {(r["case"],int(r["step"])): r for r in rows("9ko","wall_steps") if r["engine"] == "rs"}
    first = early("before",expected)
    assert len(first) == 26 and not early("after",expected)
    columns = "cuts native imports returns import_exact return_exact crossing simultaneous bonded".split()
    print("phase", "step", *columns, "import_max_nm", "return_max_nm", sep="\t")
    original = {}
    for phase,stage in (("before","9kp"),("after","9kp/review")):
        records = [r for k in range(4) for r in rows(stage, f"cuts{k}")]
        assert [(r["case"],int(r["cut"])) for r in records] == expected
        totals = {i: Counter() for i in range(10)}
        for key, r in zip(expected, records):
            name, t = key
            step = steps[key]
            assert (r["entry"],r["exit"],r["outside"],r["inside"]) == tuple(
                step[k] for k in ("enter","exit","outside","inside"))
            failed = phase == "before" and key in first
            assert r["native"] == r["to_cpp"] == "1" and r["from_cpp"] == str(int(not failed))
            assert re.fullmatch("[0-9a-f]{64}",r["checkpoint"])
            if phase == "before":
                original[key] = r
            else:
                for field, value in r.items():
                    if key not in first or not (field.startswith("import_") or field == "from_cpp"):
                        assert value == original[key][field], (key,field)
            entry, leave = r["entry"] != "-", r["exit"] != "-"
            if failed:
                assert entry and leave and t == 1
            stats = Counter(cuts=1,native=1,imports=int(not failed),returns=1,
                            crossing=int(entry or leave),simultaneous=int(entry and leave),
                            bonded=int(int(r["outside"])+int(r["inside"])>0))
            maximum = {}
            for mode in ("native","import","return"):
                count,types,rng,at,delta = [r[mode+"_"+k] for k in ("counts","types","rng","first","delta")]
                if mode == "import" and failed:
                    assert count == types == rng == at == delta == "na"
                    continue
                assert count == types == rng == "1"
                if mode == "native":
                    assert at == "-" and delta == "0"
                    continue
                if at != "-":
                    assert t+int(mode=="return") <= int(at) <= 10
                stats[mode+"_exact"] += int(at == "-")
                maximum[mode] = float(delta)
                assert 0. <= float(delta) <= tolerance
                assert at != "-" or float(delta) == 0.
            for k in (t,0):
                totals[k].update(stats)
                for leg,x in maximum.items():
                    totals[k][leg] = max(totals[k][leg],x)
        for t,values in totals.items():
            print(phase,t or "all",*(values[k] for k in columns),
                  *(f"{values[k]:.9g}" for k in ("import","return")),sep="\t")


if __name__ == "__main__":
    main()
