"""Check the recorded contact producers independently of any new reader."""
import csv
from collections import Counter
from hashlib import sha256
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parent
DIGEST = "7c7c8ebe947632c9c7dafa632c6a4897d240b002ca05042ac9fd40161f27e029"
DUAL = {"reverse", "back", "zero-back", "equal-back"}


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def verify():
    assert sha256((ROOT/"serial.tar.gz").read_bytes()).hexdigest() == DIGEST
    records = read(ROOT.parent/"9db/results.tsv")
    rows = read(ROOT/"archive.tsv")
    assert len(records) == 80 and len(rows) == 1600
    tally = Counter()
    stream = iter(rows)
    for record in records:
        case = "-".join(record[k] for k in ("shape", "case", "seed"))
        for variant in ("nominal", "adjusted"):
            orig = variant == "nominal"
            dual = record["case"] in DUAL and (orig or record["case"] != "zero-back")
            prefix = "sphere-" if record["shape"] == "sphere" else ""
            program = prefix+("cpp" if orig else {"explicit": "counted"}.get(record["reference"], record["reference"]))
            pattern = r"net \d+" if orig else (r"down \d+,up \d+" if dual else r"up \d+")
            for step in range(1, 11):
                row = next(stream)
                assert (row["case"], row["variant"], row["program"], int(row["step"])) == (
                    case, variant, program, step)
                counts = tuple(int(row[k]) for k in "reactions forward back edits transmit species".split())
                assert counts == (1+dual, 1+(dual and not orig), int(dual and orig), 0, 0, 3)
                assert re.fullmatch(pattern, row["labels"])
                assert all(re.fullmatch("[0-9a-f]{64}", row[k]) for k in ("text", "gsl"))
                tally[program, counts[1], counts[2]] += 1
    print("program", "forward", "back", "cuts", sep="\t")
    for key, total in sorted(tally.items()):
        print(*key, total, sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    verify()
