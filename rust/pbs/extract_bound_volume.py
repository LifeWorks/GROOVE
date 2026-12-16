"""Save switched-on and switched-off bound-site contact controls."""
from pathlib import Path
import sys

from assembly_reference import extract_case
from point_reference import root


def extract(run, out):
    if (run / "job.log").read_text().splitlines()[-1] != "exit=0":
        raise ValueError("incomplete bound-site reference")
    out.mkdir(parents=True, exist_ok=True)
    for stem in ("contact", "cycle", "third"):
        for flag in ("false", "true"):
            case = f"{stem}-{flag}"
            extract_case(run, root, out, "homoTrimer", case)
        same = (out / f"{stem}-true.trace").read_bytes() == (out / f"{stem}-false.trace").read_bytes()
        if same != (stem == "cycle"):
            raise ValueError(f"unexpected effect of the exclusion switch in {stem}")


if __name__ == "__main__":
    extract(*map(Path, sys.argv[1:]))
