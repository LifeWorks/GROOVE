"""Require independently derived conversion events and all prior controls."""
from pathlib import Path
import runpy

ROOT = Path(__file__).resolve().parent
BASE = ROOT.parent
CONTROLS = {
    "single": "9ls/ci/slow",
    "targets": "9mi/slow",
    "alternate": "9mi/stop",
    "addition": "9ly/slow",
    "catalysts": "9lp/review/slow",
}


def same(path, source):
    assert path.read_bytes() == source.read_bytes(), (path, source)
    print(path.relative_to(ROOT), source.relative_to(BASE),
          len(path.read_bytes().splitlines())-1, sep="\t")


if __name__ == "__main__":
    runs = runpy.run_path(str(BASE/"9mo/check.py"))
    print("rate\tstarts\tsteps\tsecond\treturns\texact_imports")
    for rate in ("slow", "stop"):
        runs["check"](ROOT/"audit", rate, False)
    print("actual\treference\trows")
    for rate in ("slow", "stop"):
        for suffix in (".tsv", "_audit.tsv", "_steps.tsv"):
            source = "9mo" if suffix == "_steps.tsv" else "9ms/audit"
            same(ROOT/"audit"/(rate+suffix), BASE/source/(rate+suffix))
    for name, prior in CONTROLS.items():
        same(ROOT/"control"/(name+".tsv"), BASE/(prior+".tsv"))
        if name in ("single", "targets", "alternate"):
            same(ROOT/"control"/(name+"_steps.tsv"), BASE/(prior+"_steps.tsv"))
