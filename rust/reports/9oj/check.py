"""Compare all archived frame digests and count each owner arrival once."""
import csv
from pathlib import Path

def summarize(root, molecules, groups):
    with (root/"motion.tsv").open() as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    cases = [
        ("rust", "rust", 0, 16), ("cpp", "cpp", 0, 16), ("mixed", "mixed", 0, 16),
        ("to_rust", "cpp", 0, 6), ("from_cpp", "rust", 6, 16),
        ("to_cpp", "rust", 0, 7), ("from_rust", "cpp", 7, 16)]
    ref = {}
    position = 0
    print("slabs", "frames", "comparisons", "cpp", "rust", "arrivals", "dimer", "ghosts", "empty", sep="\t")
    for n in (2, 3, 4):
        count = {"cpp": 0, "rust": 0}
        arrivals = dimer = halos = empty = comparisons = 0
        for label, mode, start, stop in cases:
            for t in range(start, stop+1):
                stage = rows[position:position+n]
                position += n
                assert sum(int(r["molecules"]) for r in stage) == molecules
                assert sum(int(r["complexes"]) for r in stage) == groups
                assert sum(int(r["dimer_owner"]) for r in stage) == 1
                for rank, row in enumerate(stage):
                    assert row["run"] == label
                    assert [int(row[k]) for k in ("slabs", "step", "rank")] == [n, t, rank]
                    writer = ("cpp" if t % 2 else "rust") if mode == "mixed" else mode
                    assert row["writer"] == ("cut" if t == start else writer)
                    key = n, t, rank
                    measure = [row[k] for k in ("primary", "halo", "gsl", "molecules", "complexes", "ghosts", "dimer_owner")]
                    if t > start:
                        count[writer] += 1
                        assert (row["gsl"] != ref[n, t-1, rank][0][2]) == (int(ref[n, t-1, rank][0][4]) > 0)
                    migration = [int(row["arrivals"]), int(row["dimer_arrival"])]
                    if label == "rust":
                        ref[key] = (measure, migration)
                        if t:
                            arrivals += migration[0]
                            dimer += migration[1]
                            halos += int(row["ghosts"])
                            empty += int(row["complexes"] == "0")
                    else:
                        assert measure == ref[key][0]
                        assert migration == ([0, 0] if t == start else ref[key][1])
                        comparisons += 3
        assert arrivals > 0
        print(n, n*87, comparisons, count["cpp"], count["rust"], arrivals, dimer, halos, empty, sep="\t")
    assert position == len(rows)


if __name__ == "__main__":
    summarize(Path(__file__).resolve().parent, 63, 62)
