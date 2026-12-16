"""Serial probes for template-specific center rejection on a rigid join."""
from pathlib import Path
import sys

from point_reference import run_trace, root


def probe(run, exe):
    for template, stem, number, masks in [
            ("homoTrimer", "sites/homoTrimer-contact", 2, ("all", "A", "omitted")),
            ("hetTrimer", "trimers/intrinsic-contact", 3, ("all", "A", "B", "AB", "C", "near", "nearC"))]:
        base = root / "rust/tests/fixtures" / stem
        source = root / "sample_inputs/VALIDATE_SUITE" / template
        for mask in masks:
            name = f"{template}-{mask}"
            folder = run / "templates" / name
            folder.mkdir(parents=True)
            for file in source.glob("*.mol"):
                text = file.read_text()
                if mask == "omitted":
                    text = text.replace("checkOverlap = true", "")
                elif file.stem in mask:
                    text = text.replace("checkOverlap = true", "checkOverlap = false")
                (folder / file.name).write_text(text)
            model = base.with_suffix(".inp").read_text()
            coords = base.with_suffix(".txt").read_text()
            if mask.startswith("near"):
                coords = coords.replace("40.000  40.000  40.000", "-1.700  -0.751  -1.352")
            else:
                model = model.replace("overlapSepLimit = 2.3", "overlapSepLimit = 10")
            run_trace(run / name, exe, model, number, 10, coords, templates=folder, sites=2)
            rows = (run / name / "DATA/bound_pair_time.dat").read_text().splitlines()
            print("step1", name, rows[2], flush=True)


if __name__ == "__main__":
    probe(*map(Path, sys.argv[1:]))
