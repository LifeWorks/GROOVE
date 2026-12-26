"""Inventory the self-contained readers on existing cuts. No timesteps."""
from collections import Counter
import csv
from pathlib import Path
import re
import subprocess
import sys
from tempfile import TemporaryDirectory


def check(binary, stream, name):
    header = stream.read(2048)
    if not header.startswith(b"#Parameters--update these for restart"):
        return None
    cut = re.search(rb"^currItr\s*=\s*(\d+)", header, re.M)[1].decode()
    with TemporaryDirectory() as tmp:
        # This archived deletion carries the pre-compaction index (#261).
        # Use its documented serial visitation mode from tests/turnover.rs.
        mode = ["--serial-neighbors"] if name.name == "first.stock" else []
        replay = subprocess.run([binary, *mode, "-r", name.resolve(), "-s", "1", "--until",
                                 cut, "--out", "cut"], cwd=tmp, capture_output=True,
                                text=True, timeout=30)
        record = Path(tmp) / "cut/restart.rsdat"
        reason = "" if replay.returncode == 0 else replay.stderr.strip().split("\n")[-1]
        if replay.returncode == 0 and not record.is_file():
            raise RuntimeError(f"{name}: native cut was not saved")
        return cut, replay.returncode, reason


def main(path, binary):
    base = Path("rust/tests/fixtures")
    counts = Counter()
    with (path / "archives.tsv").open("w", newline="") as f:
        tsv = csv.writer(f, delimiter="\t", lineterminator="\n")
        tsv.writerow(["file", "step", "exit", "diagnostic"])
        for name in sorted(base.rglob("*")):
            if not name.is_file():
                continue
            with name.open("rb") as stream:
                row = check(binary, stream, name)
            if row:
                counts[row[2]] += 1
                tsv.writerow([name.relative_to(base), *row])
    for key, value in counts.most_common():
        print(value, key or "imported")
    print("archives", sum(counts.values()))


if __name__ == "__main__":
    main(Path(sys.argv[1]), Path(sys.argv[2]).resolve())
