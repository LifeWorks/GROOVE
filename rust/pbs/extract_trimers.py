"""Freeze three-type assembly references, including transition frame digests."""
from extract import digest
from assembly_reference import extract_case
from pathlib import Path
import sys

run = Path(sys.argv[1]).resolve()
root = Path(__file__).resolve().parents[2]
assert (run / "job.log").read_text().splitlines()[-1] == "exit=0"
out = root / "rust/tests/fixtures/trimers"
out.mkdir(exist_ok=True)
for label, template in [("intrinsic", "hetTrimer"), ("macro", "trimer"), ("conditional", "trimer")]:
    for name in ("free", "contact", "cycle", "population"):
        case = label + "-" + name
        data = extract_case(run, root, out, template, case)
        rows = (data / "transition_matrix_time.dat").read_bytes().splitlines(keepends=True)
        assert len(rows) == 12 * 189
        blocks = [b"".join(rows[i:i+189]) for i in range(0, len(rows), 189)]
        assert blocks[-1] == blocks[-2]
        (out / (case + "-transitions.txt")).write_text(
            "".join(digest(block) + "\n" for block in blocks[:-1]))
