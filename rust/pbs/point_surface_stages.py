"""Repeated rate changes in planar contact channels with both serial readers."""
import csv
import sys
from collections import Counter
from hashlib import sha256
from pathlib import Path
from tempfile import TemporaryDirectory

from point_contact_exchange import RUN, incoming, run
from point_mixed_stages import FIELDS, blocks, stage
from point_surface_directions import split, verify

KINDS = ("forward", "reverse", "before", "after", "mirror")
CHECKS = ("first_templates", "second_templates", "restored_rules", "same_first",
          "same_second", "same_end", "direct_rules")


def prepare(src, kind, mode):
    file = src / "parms.inp"
    original = file.read_text()
    if mode != "original":
        original = split(original)
    direct = original
    up = "A(s)+B(s~U)"
    down = "A(s)+B(s~P)"
    if kind == "mirror":
        up, down = "B(s~U)+A(s)", "B(s~P)+A(s)"
    rows = []
    if mode == "original" and kind != "forward":
        rows.append((up + "<->" + down, ("onRate3Dka", "988.19", "205"),
                     ("offRatekb", "99.15", "302")))
    else:
        if mode != "back":
            rows.append((up + "->" + down, ("onRate3Dka", "988.19", "205")))
        if mode != "original":
            rows.append((down + "->" + up, ("onRate3Dka", "99.15", "302")))
    if kind in ("before", "after") and mode != "back":
        rows.append(("B(s~P)->B(s~U)", ("rate", "1000000", "750000")))
    change, reset = [], []
    for expression, *edits in reversed(rows):
        change.append(expression)
        reset.append(expression)
        for name, old, new in edits:
            change.append(f"{name}={new}")
            reset.append(f"{name}={old}")
            key = f"{name} = {old}"
            assert direct.count(key) == 1, (src, key)
            direct = direct.replace(key, f"{name} = {new}")
    for label, body in (("change", change), ("reset", reset)):
        (src / (label+".inp")).write_text(
            "start reactions\n" + "\n".join(body) + "\nend reactions\n")
    (src/"schedule.inp").write_text("start parameters\ntransitionWrite=2\nend parameters\n")
    file.write_text(direct)
    try:
        static = run(src, src/("reference-"+mode), 1,
                     ["-s", src.name[-1], "-c", "initial.txt"])
        return blocks(static)[1]
    finally:
        file.write_text(original)


def rows(src, kind, mode):
    file = src/"parms.inp"
    original = file.read_bytes()
    expected = prepare(src, kind, mode)
    args = ["-s", src.name[-1], "-c", "initial.txt"]
    for t in (1, 4, 9):
        origins = [("rust", args)]
        if mode == "original" and t == 1 and kind != "mirror":
            origins.append(("cpp", incoming(src, t)))
        for origin, start in origins:
            base = run(src, src/f"{mode}-{origin}-{t}", t, start)
            for delay in (0, min(2, 10-t)):
                record = dict(stage=mode, case=src.name, origin=origin, step=t, delay=delay,
                              reads=1, static_sha256=sha256(expected).hexdigest())
                with TemporaryDirectory(dir=src) as tmp:
                    work = Path(tmp)
                    try:
                        stage(record, src, work, base)
                        record["direct_rules"] = int(blocks(work/"first")[1] == expected)
                    except ValueError as exc:
                        record["reason"] = str(exc)
                yield record
    file.write_bytes(original)


def main(root, face, stream):
    assert face in ("sheet", "catalyst", "substrate")
    verify(Path("rust/reports/9st"), root)
    if face == "sheet":
        for kind in KINDS[:-1]:
            assert len(verify(Path("rust/reports/9su") / kind, root)) == 40
    table = csv.DictWriter(stream, fieldnames=[*FIELDS, "direct_rules", "static_sha256"],
                           delimiter="\t", lineterminator="\n", restval="-")
    table.writeheader()
    failures = Counter()
    counts = Counter()
    for kind in KINDS:
        modes = ["original"]
        if kind in ("reverse", "before", "after"):
            modes += ["both", "back"]
        for seed in range(1, 5):
            src = root/f"box-{face}{kind}-{seed}"
            for mode in modes:
                for row in rows(src, kind, mode):
                    table.writerow(row)
                    counts[row["origin"]] += 1
                    failed = tuple(k for k in CHECKS if row.get(k) != 1)
                    if failed:
                        reason = row.get("reason", failed)
                        if not failures[reason]:
                            print(row)
                        failures[reason] += 1
            stream.flush()
        print(face, kind, counts, failures)
    assert counts == {"rust": 264, "cpp": 32} and not failures, (counts, failures)


if __name__ == "__main__":
    with TemporaryDirectory(dir="/tmp") as tmp, (RUN/"edits.tsv").open("x") as out:
        main(Path(tmp), sys.argv[2], out)
