"""Recompute state and release draws across native changes to interleaved pairs."""
import csv
import os
from pathlib import Path
import sys
import domain_coupled as base

groups = ("mixed", "shared")
seeds = (1, 17, 832, 123)
settings = {
    "pause": ((0, 0), (0, 0)),
    "force": ((0, 0), (1, 1)),
    "inverse": ((2e6, 6e6), (.75, .20)),
    "back": base.cases["mixed"][:2],
}
layouts = (
    ("one", "1x1x1", 1, 1, "-", 0, 16, 0, ""),
    ("multi", "2x2x1", 4, 1, "-", 0, 16, 3, ""),
    ("now", "1x1x2", 2, 2, "multi", 1, 1, 0, "pause"),
    ("paused", "1x3x1", 3, 1, "now", 1, 16, 3, "pause"),
    ("plain", "1x1x1", 1, 1, "one", 1, 16, 0, "pause"),
    ("first", "4x1x1", 4, 1, "one", 1, 16, 4, "force"),
    ("restored", "2x1x1", 2, 2, "now", 1, 16, 3, "pause+back"),
    ("twice", "1x1x3", 3, 1, "now", 1, 1, 0, "pause+force"),
    ("early", "2x1x2", 4, 1, "twice", 1, 16, 2, "pause+force"),
    ("staged", "1x2x1", 2, 2, "paused", 6, 6, 0, "pause+inverse"),
    ("late", "1x1x1", 1, 1, "plain", 6, 16, 0, "pause+inverse"),
    ("split", "1x4x1", 4, 1, "staged", 6, 16, 4, "pause+inverse"),
    ("switched", "1x1x2", 2, 2, "multi", 1, 16, 2, "inverse"),
    ("other", "1x1x1", 1, 1, "one", 1, 16, 0, "inverse"),
    ("third", "2x1x2", 4, 1, "split", 9, 16, 3, "pause+inverse+force"),
    ("last", "1x1x1", 1, 1, "late", 9, 16, 0, "pause+inverse+force"),
)
peers = {"multi": "one", "plain": "paused", "restored": "one", "early": "first",
         "split": "late", "other": "switched", "last": "third"}


def prepare(root, directory):
    base.prepare(root, directory)
    inputs = root/"input"
    for variant in groups:
        path = inputs/f"{variant}.inp"
        text = path.read_text().replace("restartWrite=8", "restartWrite=1")
        if os.environ.get("SPHERE") == "1":
            text = text.replace("WaterBox=[40,40,40]", "isSphere=true\n    sphereR=20")
        path.write_text(text)
        rows = [x.strip() for x in text.splitlines() if "->" in x]
        assert len(rows) == 4
        for name, (free, chance) in settings.items():
            edits = []
            for i in (1, 0):
                edits.append(f"{rows[i*2+1]}\nrate={free[i]:.0f}")
                edits.append(f"{rows[i*2]}\nonRate3Dka=1e8\noffRatekb={(1-chance[i])*1e10:.0f}\nkcat={chance[i]*1e10:.0f}")
            (inputs/f"{variant}-{name}.inp").write_text("start reactions\n"+"\n".join(edits)+"\nend reactions\n")
    for name, values in [("variants", groups), ("seeds", seeds)]:
        (inputs/name).write_text("".join(f"{v}\n" for v in values))
    (inputs/"layouts").write_text("".join(" ".join(map(str, row)).rstrip()+"\n" for row in layouts))


def check(root, reader, stream=None, *, other=None, check_frames=None):
    from contextlib import nullcontext
    comparison = {}
    with ((root/"catalytic.tsv").open("w") if stream is None else nullcontext(stream)) as f:
        writer = csv.writer(f, delimiter="\t", lineterminator="\n")
        extra = "other_breaks other_coupled " if other is not None else ""
        writer.writerow(("variant seed case ranks first last free coupled reverted restored bonds breaks history "
                         + extra + "frames_sha256 changes_sha256 counts_sha256 observations_sha256").split())
        for variant in groups:
            ids = {}
            for seed in seeds:
                runs = {}
                for layout in layouts:
                    label, _, _, _, source, start, stop, _, edits = layout
                    path = root/variant/str(seed)/label
                    head = (path/f"restart-{stop}/manifest").read_text().splitlines()[0].split()
                    ident = int(head[1])
                    assert ids.setdefault(edits, ident) == ident and len(set(ids.values())) == len(ids)
                    prev = None
                    if source != "-":
                        prev = runs[source]
                        parent = root/variant/str(seed)/source/f"restart-{start}/manifest"
                        fields = parent.read_text().splitlines()[0].split()
                        before = int(fields[5] if fields[0] == "NRDM5" else fields[1])
                    def prefix(t):
                        return (ident, seed, before if t==start else ident) if edits else None
                    stage = edits.split("+")[-1]
                    row, result = base.inspect(path, reader, variant, seed, layout[:8], None,
                                               edit=settings.get(stage), parent=prev, prefix=prefix,
                                               other_chance=other[stage] if other is not None else None)
                    if check_frames is not None:
                        check_frames(variant, seed, label, result[0])
                    runs[label] = result
                    if label in peers:
                        direct = runs[peers[label]]
                        for left, right in zip(result, direct):
                            assert all(v == right[k] for k, v in left.items()), (variant, label, seed)
                    assert comparison.setdefault((seed, label),row[1:-1]) == row[1:-1]
                    writer.writerow(row)
                    f.flush()
                if reader is not None:
                    print(variant, seed, "ok", flush=True)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable Python assertions")
    {"prepare": prepare, "check": check}[sys.argv[1]](*map(Path, sys.argv[2:]))
