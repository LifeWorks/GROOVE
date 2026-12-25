"""Stock serial contact, binding and free-change declaration permutations."""
import csv
import gzip
from itertools import permutations, product
from pathlib import Path
import sys
import tarfile

from point_classes_reference import ROOT, capture_prepared, reports as base_reports

directions = ("one", "zero", "back")
seeds = (1, 123)
orders = tuple(map("".join, permutations("bcf")))
scenes = {"bind": (-2, 0, 20), "switch": (-20, 0, 2), "both": (-2, 0, 2)}
inputs = ["parms.inp", "initial.txt", "A.mol", "B.mol", "C.mol"]
reports = base_reports + ["observables_time.dat"]


def cases(direction):
    assert direction in directions
    for order, scene, seed in product(orders, scenes, seeds):
        yield f"{direction}-{order}-{scene}-{seed}", order, scene, seed


def declarations(direction):
    geometry = ("    sigma = 2.0\n    norm1 = [0,0,1]\n    norm2 = [0,0,1]\n"
                "    assocAngles = [nan,nan,nan,nan,nan]\n    bindRadSameCom = 1.1\n")
    arrow = "->" if direction == "one" else "<->"
    off = {"one": "", "zero": "    offRatekb = 0\n", "back": "    offRatekb = 988.19\n"}
    return dict(
        b="    A(s) + B(s~U) <-> A(s!1).B(s~U!1)\n    onRate3Dka = 988.19\n"
          "    offRatekb = 1e6\n    kcat = 1e8\n    coupledRxnLabel = flip\n"
          "    observeLabel = bound\n"+geometry,
        c=f"    C(s) + B(s~P) {arrow} C(s) + B(s~U)\n    onRate3Dka = 988.19\n"
          + off[direction]+"    observeLabel = hits\n"+geometry,
        f="    B(s~U) -> B(s~P)\n    rate = 0\n    rxnLabel = flip\n    observeLabel = edits\n")


def prepare(folder, direction, order, scene):
    folder.mkdir()
    gui = Path("rust/tests/fixtures/gui")
    header = (gui/"bind.inp").read_text().split("start molecules")[0]
    header = header.replace("restartWrite = 100", "restartWrite = 1")
    header = header.replace("checkPoint = 100", "checkPoint = 1\n    RNGwrite = true")
    data = ""
    for i, (letter, x) in enumerate(zip("ABC", scenes[scene]), 1):
        mol = (gui/("state/B.mol" if letter == "B" else "A.mol")).read_text()
        (folder/(letter+".mol")).write_text(mol.replace("Name = A", "Name = "+letter))
        data += f"ATOM  {i:5} COM    {letter} {i:5}    {x:8.3f}{0.:8.3f}{0.:8.3f}\n"
    state = "P" if scene == "switch" else "U"
    header += (f"start molecules\n    A : 1\n    B : 1 (s~{state})\n    C : 1\n"
               "end molecules\nstart reactions\n")
    rules = declarations(direction)
    text = header+"\n".join(rules[k] for k in order)+"end reactions\n"
    (folder/"parms.inp").write_text(text)
    (folder/"initial.txt").write_text(data)


def main(direction):
    failures = 0
    with (ROOT/"status.tsv").open("x") as status, (ROOT/"archive.tsv").open("x") as index, \
            (ROOT/"stock.tar.gz").open("xb") as raw, gzip.GzipFile(fileobj=raw, mode="wb", mtime=0) as gz, \
            tarfile.open(fileobj=gz, mode="w|") as tar:
        writer, trace = [csv.writer(f, delimiter="\t", lineterminator="\n") for f in (status, index)]
        writer.writerow(["case", "exit", "steps", "reports"])
        trace.writerow(["case", "file", "sha256"])
        for case, order, scene, seed in cases(direction):
            folder = ROOT/case
            prepare(folder, direction, order, scene)
            row = capture_prepared(case, folder, seed, tar, trace, inputs, reports, 20)
            writer.writerow(row)
            status.flush()
            index.flush()
            failures += row[1:] != [0, 10, len(reports)]
    return int(failures != 0)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    sys.exit(main(sys.argv[3]))
