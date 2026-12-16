"""Save input deltas, supplied centers and independent C++ frame digests."""
from pathlib import Path
import sys

from bulk_population import CASES
from point_reference import root


def extract(run, dest):
    if (run / "job.log").read_text().splitlines()[-1] != "exit=0":
        raise ValueError("incomplete reference")
    dest.mkdir(parents=True, exist_ok=True)
    for tag, (folder, inp, kind, width) in CASES.items():
        base = root / "sample_inputs" / folder
        mol = base / ("A_R65.mol" if tag == "birth" else "gag.mol")
        original = (base / inp).read_text().splitlines()
        prefix = ""
        if tag == "both":
            i = original.index("start parameters") + 1
            original.insert(i, "    checkPoint = 1")
            prefix = f"+{i} {original[i]}\n"
        for case in ("random", "far", "growth", "held", "cycle"):
            name = f"{tag}_{case}"
            src = run / name
            short = (src / "short.inp").read_text().splitlines()
            if len(short) != len(original) or (src / f"{kind}.mol").read_bytes() != mol.read_bytes():
                raise ValueError(f"changed input for {name}")
            edits = "".join(f"{i} {line.rstrip()}\n" for i, line in enumerate(short) if line != original[i])
            coords = (src / "start.txt").read_text() if (src / "start.txt").is_file() else ""
            trace = (src / "cpp.trace").read_text()
            counts = [list(map(int, row.split()[2].split(",")[1:])) for row in trace.splitlines()[1:]]
            expected = {"held": [0] + [1] * 10, "cycle": [0, 1] * 5 + [0]}.get(case, [0]*11)
            if [sum(row[width-1:]) for row in counts] != expected:
                raise ValueError(f"unexpected bond history for {name}")
            if case == "growth" and counts[-1][1] <= counts[0][1]:
                raise ValueError(f"missing growth for {name}")
            (dest / f"{name}.case").write_text(prefix + edits + "---\n" + coords + "---\n")
            (dest / f"{name}.trace").write_text(trace)


if __name__ == "__main__":
    extract(*map(Path, sys.argv[1:]))
