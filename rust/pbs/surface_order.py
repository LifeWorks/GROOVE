"""Reorder surface rules and site declarations while retaining the same geometry."""
from pathlib import Path
import sys

from point_reference import root, run_trace


def probe(run, exe):
    templates = root / "sample_inputs/VALIDATE_SUITE/mem_localization/SmallBox/FastDsol/IL"
    cases = root / "rust/tests/fixtures/localization"
    for mask in ("none", "A", "B", "AB"):
        folder = run / "templates" / mask
        folder.mkdir(parents=True)
        for path in templates.glob("*.mol"):
            lines = path.read_text().splitlines(keepends=True)
            if path.stem in mask:
                i, j = [k for k, line in enumerate(lines)
                        if line.split()[:1] in ([path.stem.lower()], ["m"])]
                lines[i], lines[j] = lines[j], lines[i]
            (folder / path.name).write_text("".join(lines))
        for mode in ("capture", "escape", "paircycle"):
            base = cases / f"implicit-{mode}"
            model = base.with_suffix(".inp").read_text()
            prefix, tail = model.split("start reactions")
            body, end = tail.split("end reactions")
            _, ab, am, bm = body.split("    ### ")
            model = prefix + "start reactions\n" + "".join("    ### " + r for r in (bm, ab, am)) + "end reactions" + end
            coords = base.with_suffix(".txt").read_text()
            run_trace(run / f"{mask}-{mode}", exe, model, 2, 10, coords, templates=folder, units=6)


if __name__ == "__main__":
    probe(*map(Path, sys.argv[1:]))
