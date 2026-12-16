"""Use two-site encounters on the existing seven-site template to test units."""
from pathlib import Path
import re
import sys

from point_reference import run_trace

root = Path(__file__).resolve().parents[2]
templates = root / "sample_inputs/VALIDATE_SUITE/clathrin"
fixtures = root / "rust/tests/fixtures/branches"


def prepare(mode, rapid=False):
    text = (fixtures / "1-free.inp").read_text()
    coords = (fixtures / f"1-{mode}.txt").read_text()
    # Test both exchange symmetries with the same macroscopic rate.
    # Keep the final zero-rate center exclusion in its intrinsic form.
    for key, value in (("onRate3Dka", "onRate3DMacro = 50"), ("offRatekb", "offRateMacro = 1000000")):
        text, n = re.subn(rf"(?im)^ *{key} *=.*$", "    " + value, text, count=6)
        assert n == 6
    text = text.replace("    sigma = 1.0", "    length3Dto2D = 3.5\n    sigma = 1.0")
    if rapid:
        # Just below each diffusion limit with a high release rate.
        head, tail = text.split("    clat(cd1) + clat(cd2)")
        text = head.replace("Macro = 50", "Macro = 98") + "    clat(cd1) + clat(cd2)" + tail.replace("Macro = 50", "Macro = 196")
    return text, coords


if __name__ == "__main__":
    run, exe = (Path(x).resolve() for x in sys.argv[1:])
    for mode in ("same", "distinct"):
        for label in ("macro", "rapid"):
            model, coords = prepare(mode, label == "rapid")
            run_trace(run / (label+"-"+mode), exe, model, 2, 10, coords, templates=templates, sites=7)
