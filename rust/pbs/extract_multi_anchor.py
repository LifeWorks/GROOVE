"""Freeze variable-population serial references for multi-site anchors."""
from pathlib import Path
import sys

from extract_adapter import write_case
from multi_anchor import INPUTS
from point_reference import root


def extract(run, out):
    if (run / "job.log").read_text().splitlines()[-1] != "exit=0":
        raise ValueError("unfinished multi-anchor controls")
    out.mkdir(parents=True, exist_ok=True)
    for tag, model in INPUTS.items():
        path = root / "sample_inputs" / model
        original = path.read_text().splitlines()
        if tag == "small":
            original.insert(3, "    checkPoint = 1")
        cases = ["random", "far", "wall"]
        cases += [f"{op}{seed}" for op in ("held", "escape") for seed in (123, 1, 2, 3)]
        if tag == "cluster":
            cases += [f"held{i}" for i in range(4, 12)]
            cases += [f"partial{i}" for i in range(1, 5)] + ["growth"]
        for case in cases:
            source = run / f"{tag}_{case}"
            counts = write_case(source, out, path.parent, original, b"Time (s),leg\n")
            file = out / f"{source.name}.case"
            data = file.read_text()
            if tag == "small":
                data = "+3     checkPoint = 1\n" + data
            file.write_text("\n".join(line.rstrip() for line in data.splitlines())+"\n")
            bound = [sum(row[8:11]) for row in counts]
            if any(n+row[0] != counts[0][0] for row, n in zip(counts, bound)):
                raise ValueError(f"carrier imbalance in {source.name}")
            if case == "held10" and bound != [0, 1, 1, 2, 2]+[3]*6:
                raise ValueError("missing three simultaneous anchors")
            if case == "partial4" and not any(a==2 and b==1 for a,b in zip(bound,bound[1:])):
                raise ValueError("missing partial release")
            if case == "growth" and [r[7] for r in counts] != [1,2,3,5,5,5,5,5,5,6,7]:
                raise ValueError("unexpected birth sequence")


if __name__ == "__main__":
    extract(*map(Path, sys.argv[1:]))
