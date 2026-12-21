"""Verify which transfers coincide with the first destination bond."""
import csv
from itertools import product
from pathlib import Path

expected = set(product(("held", "cycle"), ("1", "17", "123", "832"),
                       ("1.05", "2.0"), ("enter", "exit")))
together = {"enter": 0, "exit": 0}
crossed = exact = 0
with Path(__file__).with_name("concurrent.tsv").open() as f:
    for row in csv.DictReader(f, delimiter="\t"):
        key = tuple(row[k] for k in "case seed distance direction".split())
        expected.remove(key)
        assert row["count"] == row["rng"] == "-" and row["native"] == "1", key
        for flag, delta in (("xyz", "fresh_delta"), ("from_cpp", "import_delta"), ("to_cpp", "return_delta")):
            limit = float(row[delta])
            assert 0 <= limit <= 1.000001e-6
            if row[flag] != ("-" if flag == "xyz" else "1"):
                assert limit > 0, key
        exact += row["result"] == "same"
        cross, bond = row["rs_cross"], row["rs_bond"]
        assert (row["cpp_cross"], row["cpp_bond"]) == (cross, bond)
        if cross != "-":
            crossed += 1
            together[row["direction"]] += cross == bond
assert not expected and exact == 30 and crossed == 15 and together == {"enter": 8, "exit": 6}
print("32 native splits, 64 serial comparisons, 15 transfers, 14 simultaneous first bonds")
