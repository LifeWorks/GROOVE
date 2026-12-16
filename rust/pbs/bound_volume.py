"""Compare serial visits to occupied sites on simple two-site bodies."""
from pathlib import Path
import sys

from point_reference import root, run_trace


def probe(run, exe):
    folder = root / "sample_inputs/VALIDATE_SUITE/homoTrimer"
    for case in ("contact", "cycle", "third"):
        stem = "cycle" if case == "cycle" else "contact"
        base = root / f"rust/tests/fixtures/sites/homoTrimer-{stem}"
        model = base.with_suffix(".inp").read_text()
        coords = base.with_suffix(".txt").read_text()
        copies = 2
        if case == "third":
            model = model.replace("A : 2", "A : 3")
            coords += "ATOM      3 COM    A     3       3.500   1.000   0.000\n"
            copies = 3
        for flag in ("false", "true"):
            text = model.replace("    sigma =", f"    excludeVolumeBound = {flag}\n    sigma =")
            assert text.count("excludeVolumeBound") == 1
            dest = run / f"{case}-{flag}"
            run_trace(dest, exe, text, copies, 10, coords, templates=folder, sites=2)
            print(dest.name, [x.split()[1] for x in (dest / "cpp.trace").read_text().splitlines()[2:]])


if __name__ == "__main__":
    probe(*map(Path, sys.argv[1:]))
