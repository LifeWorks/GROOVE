"""Reconcile the compartment test names at the two pinned revisions."""
from pathlib import Path
import json
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1]/"tools"))
import round_selections as scope


def main():
    old, current = HERE.parent/"9oa", HERE.parent/"9pa"
    def log(stage, job):
        rev = json.loads((stage/"config.json").read_text())["revision"]
        return scope.read_log(HERE/f"{job}.log.txt", rev)
    rows = {key: (expected, actual) for key, expected, actual in
            scope.review(current, HERE/"348661.log.txt", HERE/"348666.log.txt")}
    assert len(rows) == 21
    assert rows["functional"][1] == sorted(scope.all_passed(log(current, 348662)))
    before = set(scope.all_passed(log(old, 348096)))
    after = set(scope.all_passed(log(current, 348678)))
    assert rows["9lh_directions"] == (13, sorted(after))
    assert before < after and len(before) == 13
    assert after-before == {
        ("tests/coupled.rs", "transit::add_two_residents_and_a_third_passage_at_the_same_compartment_cut"),
        ("tests/coupled.rs", "transit::compartment_additions_retain_side_and_transfer_constraints"),
    }
    assert after <= set(rows["serial_ci"][1])
    assert [(key, len(names)) for key, (planned, names) in rows.items()
            if planned != len(names)] == [("9lh_directions", 15)]
    print("target", "test", "348096", "348678", "348661", sep="\t")
    for pair in sorted(after):
        print(*pair, int(pair in before), 1, 1, sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main()
