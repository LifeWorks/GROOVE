"""Check two-arrow controls against the unchanged GUI declarations."""
from collections import Counter
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "9sw"))
from check import FIELDS, jobs, rows


def verify():
    kinds = ["reverse", "before", "after"]
    jobs("9tc", "3eb95af9b825f15c6af4674770e32c93abd972ea", {k: (0, 0) for k in kinds})
    fresh = rows("9tb", "sheet_fresh")
    all_keys = set()
    counts = Counter()
    for kind in kinds:
        records = rows("9tc", kind)
        assert records.keys() == {(f"box-sheet{kind}-{s}", t)
                                  for s in range(1, 5) for t in range(1, 11)}
        for key, row in records.items():
            before = fresh[key]
            assert key not in all_keys
            all_keys.add(key)
            assert all(row["old_"+k] == before[k] for k in FIELDS)
            assert row["old_net"] == before["cpp_net"]
            assert row["rust_net"] == before["rust_net"]
            assert all(row[k] == "1" for k in FIELDS)
            assert float(row["error"]) <= 1e-10
            assert row["cpp_gsl"] == row["rust_gsl"]
            assert row["cpp_up"] == row["rust_up"] and row["cpp_back"] == row["rust_back"]
            assert int(row["rust_net"]) == int(row["cpp_up"]) - int(row["cpp_back"])
            counts["old"] += all(row["old_"+k] == "1" for k in FIELDS)
            if key[1] == 10:
                counts["up"] += int(row["cpp_up"])
                counts["back"] += int(row["cpp_back"])
    print(f"{len(all_keys)} exact two-arrow frames, {counts['old']} original exact frames, "
          f"{counts['up']} forward and {counts['back']} reverse events")


if __name__ == "__main__":
    assert __debug__
    verify()
