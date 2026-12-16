"""Compare serial visits to occupied sites on simple two-site bodies."""
from pathlib import Path
import re
import sys

from point_reference import root, run_trace


def probe(run, exe, spherical, shift):
    folder = root / "sample_inputs/VALIDATE_SUITE/homoTrimer"
    for case in ("contact", "cycle", "third"):
        stem = "cycle" if case == "cycle" else "contact"
        base = root / f"rust/tests/fixtures/sites/homoTrimer-{stem}"
        model = base.with_suffix(".inp").read_text()
        if spherical:
            model, n = re.subn(r"    WaterBox = .*", "    isSphere = true\n    sphereR = 100", model)
            assert n == 1
        coords = base.with_suffix(".txt").read_text()
        copies = 2
        if case == "third":
            model = model.replace("A : 2", "A : 3")
            coords += "ATOM      3 COM    A     3       3.500   1.000   0.000\n"
            copies = 3
        if shift:
            if not spherical or shift != 96:
                raise ValueError("only the 96 nm spherical wall probe is supported")
            coords = "".join(f"{line[:46]}{float(line[46:54])+shift:8.3f}\n"
                             for line in coords.splitlines())
        for flag in ("false", "true"):
            text = model.replace("    sigma =", f"    excludeVolumeBound = {flag}\n    sigma =")
            assert text.count("excludeVolumeBound") == 1
            dest = run / f"{case}-{flag}"
            run_trace(dest, exe, text, copies, 10, coords, templates=folder, sites=2)
            print(dest.name, [x.split()[1] for x in (dest / "cpp.trace").read_text().splitlines()[2:]])


if __name__ == "__main__":
    probe(Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3] == "sphere", int(sys.argv[4]))
