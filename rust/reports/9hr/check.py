"""Verify both the selected radii and all independently recomputed grid values."""
import csv
from hashlib import sha256
from pathlib import Path
import sys

import measure as m


def check(root):
    files = [group+suffix for group in m.jobs for suffix in m.mapping.values()]+["comparison.tsv"]
    assert (m.here/"tables.sha256").read_text() == "".join(
        f"{sha256((m.here/f).read_bytes()).hexdigest()}  {f}\n" for f in files)
    if root is not None:
        for name, data in m.collect(root).items():
            assert (m.here/name).read_bytes() == data
    saved = m.here/"comparison.tsv"
    assert m.table(m.here) == saved.read_text()
    with saved.open() as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    assert len(rows) == 1056
    for k in m.rates.values():
        values = [r for r in rows if float(r["rate"]) == k]
        assert len(values) == 352
        max_change = max(abs(float(r["n512"])-float(r["n1024"])) for r in values)
        error = max((float(r["absolute_error"]), r["index"]) for r in values)
        print(f"k={k} 352 refined radii. Max change {max_change}, max error and index {error}")


if __name__=="__main__":
    if not __debug__ or len(sys.argv)>2:
        raise SystemExit("check.py [target/pbs]")
    check(Path(sys.argv[1]) if len(sys.argv)>1 else None)
