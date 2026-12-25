"""Cross-check the rate table, restart labels, and coverage from the three jobs."""
from collections import Counter
from itertools import product
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "9sw"))
from check import data, jobs


def verify():
    kinds = ("forward", "reverse", "before", "after", "mirror")
    faces = ["sheet", "catalyst", "substrate"]
    jobs("9td", "d961a139e4138f7671f91d57e33e93c5c825f90e", {
        "space": (0, 69), "serial": (0, 934), "functional": (0, 813),
        **{f: (0, 0) for f in faces},
    })
    counts = Counter()
    for face in faces:
        rows = data("9td", face)
        assert len(rows) == 296
        pending = set()
        rules = {}
        for kind, seed in product(kinds, range(1, 5)):
            case = f"box-{face}{kind}-{seed}"
            modes = ["original"] if kind in ("forward","mirror") else ["original", "both", "back"]
            for mode, step in product(modes, (1, 4, 9)):
                for delay in (0, min(2,10-step)):
                    pending.add((case, mode, "rust", step, delay))
                    if mode == "original" and step == 1 and kind != "mirror":
                        pending.add((case, mode, "cpp", step, delay))
        for r in rows:
            key = r["case"], r["stage"], r["origin"], int(r["step"]), int(r["delay"])
            pending.remove(key)
            assert r["reason"] == "-"
            assert all(r[k] == "1" for k in [
                "reads", "order", "same_first", "same_second", "same_end",
                "first_templates", "second_templates", "restored_rules", "direct_rules"])
            assert all(len(r[k]) == 64 for k in ["first_order", "restored_order",
                                                  "final_sha256", "rng_sha256", "static_sha256"])
            assert r["first_order"] == r["restored_order"]
            assert rules.setdefault(key[:2], r["static_sha256"]) == r["static_sha256"]
            counts["live"] += int(r["histories"])
            counts[key[2]] += 1
            counts[key[1]] += 1
        assert not pending
        for case, mode in rules:
            if mode == "back":
                assert rules[case, mode] != rules[case, "both"]
    assert counts == dict(live=745, cpp=96, rust=792, original=456, both=216, back=216)
    print("888 edits with 745 live histories, 96 stock starts and 792 native starts")


if __name__ == "__main__":
    assert __debug__
    verify()
