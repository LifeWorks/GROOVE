"""Follow an existing bond across a switch and replay the immediate release cuts."""
import csv
from itertools import product
from pathlib import Path
import re
import sys
from zipfile import ZipFile

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parents[1]/"pbs"))
replay = len(sys.argv) == 2
if not replay:
    sys.argv.append(".")
from domain_assembly_conditions import setup, fields, runs, run, validate, observe, digest, metrics
from domain_assemblies import table


def verify(case, rows, saved):
    shape, reverse, gate = case.split("-")
    partner = "B" if gate == "U" else "C"
    expected = "."+partner*3+"P"*7
    by_tag = {}
    assert len(rows) == len(runs)
    for row, (tag, grid, workers, first, last, parent, prefix, ref) in zip(rows, runs):
        n = int(grid[0])*int(grid[2])*int(grid[4])
        assert (row["case"], row["run"]) == (case, tag)
        assert [int(row[k]) for k in ("ranks","threads","start","end","prefix")] == [n,workers,first,last,prefix]
        assert row["trace"] == expected[first:last+1]
        assert int(row["associations"]) == int(first < 1 <= last)
        assert int(row["releases"]) == int(first < 4 <= last)
        assert int(row["max_bonds"]) == int(first < 4 and last >= 1)
        assert int(row["migrated_linked"]) <= int(row["migrated"])
        assert int(row["cross"]) <= int(row["associations"])
        assert (int(row["bytes"]) == 0) == (n == 1 or first == last)
        assert all(re.fullmatch("[a-f0-9]{64}", row[k]) for k in fields)
        if ref and first == int(by_tag[ref]["start"]):
            assert all(row[k] == by_tag[ref][k] for k in fields)
        by_tag[tag] = row
    files = {name: saved.read(case+"/"+name) for name in ("manifest","rank-0.bin","rank-1.bin")}
    header, *extra = files["manifest"].decode().splitlines()
    version, model, step, seed, size, ranks, previous = header.split()
    assert (version,step,seed,size,ranks,previous) == ("NRAM3","3","123","3","2",model)
    assert len(extra) == 5 and all(files.values())
    if replay:
        folder = setup(shape, int(reverse), gate)
        # Both potential partners have negative z, A has z = 0. Put
        # the initial cut in z so both binding choices cross owners.
        probe, ranks = run(folder, 0, 1, "cross_z", "1x2x2", 1)
        initial = validate(probe, ranks, 0, 1, "ABC")
        assert all(digest(initial[k]) == by_tag["one"][k] for k in fields)
        assert metrics(probe, ranks, 0, 1, 3)[1:4] == [1,1,0]
        checkpoint = folder/"release/restart-3"
        checkpoint.mkdir(parents=True)
        for name, data in files.items():
            (checkpoint/name).write_bytes(data)
        dest, n = run(folder, 3, 10, "final_many", "2x2x1", 1, "release", ("flip","release"), hierarchical=True)
        merged = validate(dest, n, 3, 10, "ABC")
        reference = by_tag["final_many"]
        assert observe(merged, 3, 10, gate) == reference["trace"]
        assert all(digest(merged[k]) == reference[k] for k in fields)
        assert metrics(dest, n, 3, 10, 3) == list(map(int, list(reference.values())[8:18]))
    return [case,partner,len(rows),by_tag["four"]["cross"],
            sum(int(r["migrated_linked"]) for r in rows),expected]


def check():
    rows = table(here/"conditional_domains.tsv")
    assert len(rows) == 120
    labels = ["-".join(key) for key in product(("box","sphere","wall"),"01","UP")]
    print("case\tpartner\tintervals\tcross\tlinked_moves\ttrace")
    with ZipFile(here/"cuts.zip") as saved:
        assert len(saved.namelist()) == 3*len(labels)
        results = [verify(name, rows[i*10:i*10+10], saved) for i,name in enumerate(labels)]
        for r in results:
            print(*r, sep="\t")
    assert all(int(r[3]) == int(r[1] == "B" and not r[0].startswith("wall")) for r in results)
    assert all(r[4] > 0 for r in results)
    if replay:
        print("Verified 12 cross-owner joins and 12 changed-grid releases, 168 physical digests and 120 release counters")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    check()
