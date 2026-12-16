"""Single planar anchor and three spectator sites on a rigid body."""
from pathlib import Path
import shutil
import sys

from point_reference import root, run_trace


def probe(run, exe, rotation):
    source = root / "sample_inputs/VALIDATE_SUITE/mem_localization/SmallBox/FastDsol/IL"
    cases = root / "rust/tests/fixtures/localization"
    dr = {"fixed": "0", "rotating": "0.5"}[rotation]
    for anchor in (0, 2):
        folder = run / "templates" / str(anchor)
        folder.mkdir(parents=True)
        shutil.copy(source / "M.mol", folder)
        sites = ["x 0.20 0 0", "y 0 0.15 0", "z 0 0 0.25"]
        sites.insert(anchor, "m 0 0 -0.1")
        (folder / "A.mol").write_text("\n".join([
            "Name = A", "D = [50,50,50]", f"Dr = [{dr},{dr},{dr}]", "COM 0 0 0",
            *sites, "bonds = 4", "com x", "com y", "com z", "com m", ""]))
        for mode in ("free", "capture", "escape", "wall"):
            stem = "escape" if mode == "escape" else "capture"
            base = cases / f"implicit-{stem}"
            header, _, am, _ = base.with_suffix(".inp").read_text().split("    ### ")
            model = header.replace("    B : 1", "") + "    ### " + am + "end reactions\n"
            z = 0 if mode == "free" else -374.972
            x = -234.65 if mode == "wall" else 0.079
            pos = f"ATOM      1 COM    A     1    {x:8.3f}{0.057:8.3f}{z:8.3f}\n"
            run_trace(run / f"{anchor}-{mode}", exe, model, 1, 10, pos, templates=folder, units=5)


if __name__ == "__main__":
    probe(Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3])
