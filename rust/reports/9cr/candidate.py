"""Select a recorded release run for both offline and retained-PBS checks."""
from argparse import ArgumentParser
import csv
from pathlib import Path


def select(inventory=False):
    if not __debug__:
        raise RuntimeError("Run without -O so all evidence assertions execute")
    parser = ArgumentParser()
    parser.add_argument("--stage", choices=("9cr", "9cs"), default="9cr")
    group = parser.add_mutually_exclusive_group()
    group.add_argument("pbs", nargs="?", type=Path)
    if inventory:
        group.add_argument("--sources", action="store_true")
    args = parser.parse_args()
    args.here = Path(__file__).resolve().parents[1] / args.stage
    if args.stage == "9cs":
        args.revision = "bfd3eab40e6094564267ca717044f747713ee386"
        args.functional = 470
        with (args.here / "supplement.tsv").open() as f:
            extra = list(csv.DictReader(f, delimiter="\t"))
        args.jobs = {r["test"]: r["job"] for r in extra}
        assert len(extra) == len(set(args.jobs.values())) == 5
        assert set(args.jobs) == {"physics_controls", "mixed_placement", "suite", "secondary", "rayon"}
    else:
        args.revision = "6fcf1eae26aa579d2e187cc67bf67f0c1319fdf8"
        args.functional = 469
        args.jobs = {"suite": 316754, "secondary": 316756, "rayon": 316761}
    return args
