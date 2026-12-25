"""Reconcile the additional compartment check without adjusting the original plan."""
import csv
from hashlib import sha256
from pathlib import Path

ROOT = Path(__file__).resolve().parent


def record(name):
    with (ROOT/(name+".tsv")).open() as f:
        rows = [r for r in csv.DictReader(f, delimiter="\t") if r["test"] == "9lh_directions"]
    assert len(rows) == 1
    return rows[0]


def tests(path):
    lines = path.read_text().splitlines()
    assert lines[-1] == "exit=0"
    return sorted(line[5:-7] for line in lines if line.startswith("test ") and line.endswith(" ... ok"))


def main():
    path = ROOT/"348000.log.txt"
    d, outcome = record("decisions"), record("outcomes")
    assert d["changes"] == "tests" and d["job"] == outcome["job"] == "348000"
    assert sha256(path.read_bytes()).hexdigest() == outcome["log_sha256"]
    original = tests(ROOT.parent/"9lh/346877.log.txt")
    latest = tests(path)
    extra = "distributed::space::assemblies::tests::rigid_compartment_piece_rejects_a_label_on_the_other_side"
    assert len(original) == int(d["planned_tests"]) == 12
    assert len(latest) == int(d["tests"]) == 13
    assert sorted(original+[extra]) == latest
    print("test\t346877\t348000")
    for name in latest:
        print(name, original.count(name), latest.count(name), sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main()
