"""Retain six distinct traces and verify each equivalent template mask."""
from pathlib import Path
import sys

from assembly_reference import extract_tables


def extract(run, out):
    if (run / "job.log").read_text().splitlines()[-1] != "exit=0":
        raise ValueError("incomplete overlap reference")
    out.mkdir(parents=True, exist_ok=True)
    groups = {
        "homoTrimer-all": (),
        "homoTrimer-A": ("omitted",),
        "hetTrimer-all": ("C",),
        "hetTrimer-A": ("B", "AB"),
        "hetTrimer-near": (),
        "hetTrimer-nearC": (),
    }
    for case, equivalents in groups.items():
        source = run / case
        for mask in equivalents:
            other = run / (case.split("-")[0] + "-" + mask)
            for path in ("cpp.trace", "DATA/bound_pair_time.dat", "DATA/event_counters_time.dat"):
                if (source / path).read_bytes() != (other / path).read_bytes():
                    raise ValueError(f"{other} differs for {path}")
        (out / f"{case}.trace").write_bytes((source / "cpp.trace").read_bytes())
        extract_tables(source, out, case)


if __name__ == "__main__":
    extract(*map(Path, sys.argv[1:]))
