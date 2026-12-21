"""Select a recorded release run for both offline and retained-PBS checks."""
from argparse import ArgumentParser
import csv
from pathlib import Path


STAGES = {
    "9cr": ("6fcf1eae26aa579d2e187cc67bf67f0c1319fdf8", 469),
    "9cs": ("bfd3eab40e6094564267ca717044f747713ee386", 470),
    "9ct": ("f39e5a9548cbc227038b489cb3a0a1a497856b57", 471),
    "9cu": ("5a6f5469f20291b8dca08da0e80180004e78878f", 471),
    "9cv": ("13921dc776d31ab8311ad64e7c1109415c39494c", 472),
}


def select(inventory=False, default="9cr"):
    if not __debug__:
        raise RuntimeError("Run without -O so all evidence assertions execute")
    parser = ArgumentParser()
    parser.add_argument("--stage", choices=[s for s in STAGES if s >= default], default=default)
    group = parser.add_mutually_exclusive_group()
    group.add_argument("pbs", nargs="?", type=Path)
    if inventory:
        group.add_argument("--sources", action="store_true")
    args = parser.parse_args()
    args.here = Path(__file__).resolve().parents[1] / args.stage
    args.revision, args.functional = STAGES[args.stage]
    if args.stage == "9cr":
        args.jobs = {"suite": 316754, "secondary": 316756, "rayon": 316761}
    else:
        with (args.here / "supplement.tsv").open() as f:
            extra = list(csv.DictReader(f, delimiter="\t"))
        args.jobs = {r["test"]: r["job"] for r in extra}
        required = {"physics_controls", "mixed_placement", "suite", "secondary", "rayon"}
        if args.stage >= "9ct":
            required.add("consumers")
        if args.stage >= "9cu":
            required.update(("continuation", "downstream"))
        assert len(extra) == len(set(args.jobs.values())) == len(required)
        assert set(args.jobs) == required
    return args
