"""Recount both ordered state trials and compare the observed single trial."""
import csv
from itertools import product
from pathlib import Path

BASE = Path(__file__).resolve().parent


def table(path):
    with path.open() as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def main():
    modes = ("stock", "fast")
    calls = ("twice", "once")
    direct = {(r["mode"], int(r["step"])): r for r in table(BASE.parent/"9ou/direct.tsv")}
    passes = table(BASE/"passes.tsv")
    vectors = table(BASE/"vectors.tsv")
    assert len(passes) == len(vectors) == 48
    print("mode\tcalls\tfirst_up\tfirst_pu\tsecond_up\tsecond_pu\tboth\tmpi_rows\tmpi_rng\tmpi_record\tserial_rows\tserial_rng")
    for i, (mode, call) in enumerate(product(modes, calls)):
        sums = [0]*10
        previous = "U"*108
        for step in range(1, 13):
            index = i*12+step-1
            row, vec = passes[index], vectors[index]
            for source in (row, vec):
                assert (source["mode"], source["calls"], int(source["step"])) == (mode, call, step)
            a, b, c = (vec[name] for name in ("before", "middle", "after"))
            assert previous == a and all(len(s) == 108 and set(s) <= set("UP") for s in (a, b, c))
            assert call != "once" or a == b
            counts = [sum(u == x and v == y for u, v in zip(left, right))
                      for left, right in ((a, b), (b, c)) for x, y in ("UP", "PU")]
            counts.append(sum(x != y and y != z for x, y, z in zip(a, b, c)))
            assert counts == [int(row[k]) for k in ("general_up", "general_pu", "dedicated_up", "dedicated_pu", "both")]
            assert counts[-1] == 0 and [int(row[k]) for k in "UP"] == [c.count(k) for k in "UP"]
            ref = direct[mode, step]
            assert row["time"] == ref["time"]
            assert int(row["mpi_counts"]) == int(all(row[k] == ref[k] for k in "UP"))
            if call == "twice":
                assert row["mpi_counts"] == row["mpi_rng"] == row["mpi_record"] == "1"
            if step == 12:
                assert row["serial_counts"] == row["serial_rng"] == "-"
            elif call == "once":
                assert row["serial_counts"] == row["serial_rng"] == "1"
            counts.extend(int(row[k]) if row[k] != "-" else 0
                          for k in ("mpi_counts", "mpi_rng", "mpi_record", "serial_counts", "serial_rng"))
            sums = [x+y for x, y in zip(sums, counts)]
            previous = c
        print(mode, call, *sums, sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main()
