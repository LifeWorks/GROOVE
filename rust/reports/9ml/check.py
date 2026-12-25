"""Keep original outcomes distinct from Rust and return checks."""
import csv
from itertools import product
from pathlib import Path

ROOT = Path(__file__).resolve().parent


def records(folder, name):
    with (folder / (name+".tsv")).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def check(tag, rate):
    before, current = records(ROOT.parent/"9mi", rate), records(ROOT, tag)
    assert len(before) == len(current) == 72
    assert (ROOT.parent/f"9mi/{rate}_steps.tsv").read_bytes() == (ROOT/(tag+"_steps.tsv")).read_bytes()
    imports = 0
    for ref, row in zip(before, current):
        assert ref["incoming"] == "ok"
        eligible = tag.startswith("alt_") and row["first"] == "syn" and row["case"] != "dual"
        assert row["incoming"] == ("import" if eligible else "exit--6")
        assert {**row, "incoming": "ok"} == ref
        imports += eligible
    print(tag, len(current), 4*len(current), 4*len(current), 2*len(current), imports,
          len(current)-imports, sep="\t")


if __name__ == "__main__":
    print("test\tstarts\tnative\tserial\treturns\timport_rejected\toriginal_missing")
    for order, rate in product(("alt", "both"), ("slow", "stop")):
        check(order+"_"+rate, rate)
