"""Repartition free and release-triggered switches at a planar boundary."""
from collections import Counter
import csv
import os
from pathlib import Path
import sys

import domain_catalytic as catalytic

planar = os.environ["PLANAR_TYPES"]
face = -20.


def prepare(root, base):
    catalytic.prepare(root, base)
    inputs = root/"input"
    for name in planar:
        template = inputs/(name + ".mol")
        old = template.read_text()
        assert old.count("D = [5.0,5.0,5.0]") == 1
        template.write_text(old.replace("D = [5.0,5.0,5.0]", "D = [5.0,5.0,0]\nisLipid=true"))
    for group in catalytic.groups:
        path = inputs/(group + ".txt")
        # All pairs start at contact on the lower face. Only the soluble
        # endpoint is free to leave the face in the mixed cases.
        lines = path.read_text().splitlines()
        assert len(lines) == 8 and all(float(line[-8:]) == 0 for line in lines)
        path.write_text("".join(f"{line[:-8]}{face:8.3f}\n" for line in lines))


def check(root, reader):
    totals = Counter()
    with (root/"plane.tsv").open("w") as out, (root/"catalytic.tsv").open("w") as result:
        writer = csv.writer(out, delimiter="\t", lineterminator="\n")
        writer.writerow(("planar", "variant", "seed", "case", "frames", "fixed", "away", "bound"))

        def inspect(variant, seed, case, data):
            observed = Counter()
            for frame in data.values():
                for kind, _, xyz, partner in frame.values():
                    assert all(abs(x) <= 20 for x in xyz)
                    if "AB"[kind] in planar:
                        assert xyz[2] == face
                        observed["fixed"] += 1
                    elif xyz[2] > face:
                        observed["away"] += 1
                    if kind == 0 and partner is not None:
                        observed["bound"] += 1
            assert observed["fixed"] == 4*len(planar)*len(data)
            totals.update(observed)
            writer.writerow((planar, variant, seed, case, len(data),
                             *(observed[k] for k in ("fixed", "away", "bound"))))

        catalytic.check(root, reader, result, check_frames=inspect)

    with (root/"catalytic.tsv").open() as result:
        rows = list(csv.DictReader(result, delimiter="\t"))
    assert len(rows) == len(catalytic.groups)*len(catalytic.seeds)*len(catalytic.layouts)
    assert totals["bound"] and (totals["away"] > 0) == (planar != "AB")
    for field in ("free", "coupled", "bonds", "breaks"):
        assert sum(int(r[field]) for r in rows if r["case"] == "one") > 0, field
    print(planar, totals)


if __name__ == "__main__":
    if not __debug__ or planar not in ("A", "B", "AB") or os.environ.get("SPHERE") == "1":
        raise SystemExit("select A, B or AB in a box with assertions enabled")
    {"prepare": prepare, "check": check}[sys.argv[1]](*map(Path, sys.argv[2:]))
