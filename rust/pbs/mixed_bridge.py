"""Measure serial ID handoff with a shared or separate birth and removal template."""
import csv
import os
from pathlib import Path
import sys

import mixed_bodies as case
from site_switch import root
from turnover_bridge import marker, read


def check(mode):
    assert mode in ("standard", "diagnostic")
    old = "box" if mode == "standard" else mode
    stage = os.environ.get("MIXED_CONTROL", "9jj")
    assert stage in ("9jj", "9jl", "9jt")
    separate = stage == "9jt"
    entries = read(Path(f"rust/reports/{stage}/{old}.tsv"))
    assert len(entries) == 48
    case.executable = root/(mode+"-cpp")
    case.root = root/mode
    case.root.mkdir()
    with (root/(mode+".tsv")).open("w") as output, (root/(mode+"_cuts.tsv")).open("w") as cuts:
        report = csv.writer(output, delimiter="\t", lineterminator="\n")
        details = csv.writer(cuts, delimiter="\t", lineterminator="\n")
        report.writerow(entries[0])
        fields = "target sink" if separate else "target"
        details.writerow((fields+" mode seed cut old new frames identity_diff rng_diff").split())
        for entry in entries:
            target, schedule, seed = int(entry["target"]), entry["mode"], int(entry["seed"])
            sink = int(entry["sink"]) if separate else None
            args = [target, sink, schedule, seed] if separate else [target, schedule, seed]
            print(mode,*args)
            values = args + case.run(target, schedule, seed, save_all=True, sink=sink)
            got = dict(zip(entry,map(str,values)))
            assert len(got) == len(entry) and all(got[k] == entry[k] for k in got if not k.startswith("to_cpp")), (got,entry)
            report.writerow(values)
            folder = case.root/case.name(target, schedule, seed, sink)
            for t in (2,6):
                sub = folder/str(t)
                expected = folder/"rs/RESTARTS"
                returned = sub/"back/RESTARTS"
                assert marker(sub/"split/restart.dat") == marker(expected/f"restart{t}.dat")
                first = rng = "-"
                for step in range(t+1,11):
                    ids = marker(returned/f"restart{step}.dat")
                    assert ids[0] == step
                    if separate:
                        assert set(range(ids[1]))-set(ids[2]) <= {sink}, (folder,t,step,ids)
                    else:
                        assert {0,1,2}-{target} <= set(ids[2])
                    if first == "-" and ids != marker(expected/f"restart{step}.dat"):
                        first = step
                    if rng == "-" and (returned/f"rng_state{step}").read_bytes()[:4996] != (
                            expected/f"rng_state{step}").read_bytes()[:4996]:
                        rng = step
                key = "to_cpp"+str(t)
                if got[key] == "1":
                    assert first == rng == "-"
                details.writerow([*args,t,entry[key],got[key],10-t,first,rng])
            output.flush()
            cuts.flush()


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    check(sys.argv[1])
