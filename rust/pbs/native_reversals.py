"""Check a known binary series on the 1250 x 810 X11 qualification display."""
import csv
from pathlib import Path
import subprocess
import sys


def coverage(path):
    rgb = subprocess.check_output(["convert", path, "-depth", "8", "rgb:-"])
    assert len(rgb) == 1250 * 810 * 3

    def colored(x, y):
        i = 3 * (1250*y + x)
        r, g, b = rgb[i:i+3]
        return (r > g+64 and r > b+86) or (b > r+63 and b > g+58)

    # Identify the two horizontal plateaus in the flat final third of the plot.
    levels = [y for y in range(265, 662) if sum(colored(x, y) for x in range(925, 1100)) > 145]
    high, low = min(levels), max(levels)
    assert 355 <= low-high <= 369 and len(levels) <= 9, levels
    # Exclude one stroke width plus the single-pixel antialiasing fringe.
    above = sum(colored(x, y) for y in range(265, high-4) for x in range(342, 690))
    below = sum(colored(x, y) for y in range(low+5, 662) for x in range(342, 690))
    # Reversals themselves must still be visible in the first forty microseconds.
    crossed = sum(colored(x, 445) for x in range(342, 690))
    assert crossed > 30, crossed
    print(path, "plateau y", high, low, "pixels outside", above, below, "crossings", crossed)
    return above + below


path = Path("series/box_bind_protein/DATA/copy_numbers_time.dat")
with path.open() as stream:
    rows = list(csv.DictReader(stream))
values = [(int(r["A(a)"]), int(r["A(a!1).IL(m!1)"])) for r in rows]
assert set(values) == {(0, 1), (1, 0)} and len(rows) == 1001
assert coverage(sys.argv[1]) > 0
for name in sys.argv[2:]:
    assert coverage(name) == 0
print("PASS binary source, visible crossings and no overshoot outside the measured stroke")
