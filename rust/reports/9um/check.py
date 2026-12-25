"""Count new passage events without repeated grid segments."""
from pathlib import Path
import sys

folder = Path(__file__).resolve().parent
sys.path.insert(0, str(folder.parent/"9ul"))
from check import distributed


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    print("engine\tsetup\tmode\tseed\tI_2_3\tO_2_3\tI_7_10\tO_7_10\told_1_6\told_7_10")
    rows = list(distributed(folder, extra=True))
    assert len(rows) == 15 and min(map(sum, zip(*(row[4:8] for row in rows)))) > 0
    for row in rows:
        print(*row, sep="\t")
