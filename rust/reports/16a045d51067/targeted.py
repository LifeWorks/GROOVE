"""Recheck all seven formatting boundaries from two raw PBS runs."""
import struct
import sys
from pathlib import Path


def sample(source, split, step, row, axis, name):
    # The Rust probe includes the imported frame. C++ starts one step later.
    index = (step - split - int(name == "ap2")) * 10800 + 3 * (row - 40000) + axis
    with (source / str(split) / (name + ".bin")).open("rb") as raw:
        raw.seek(index * 8)
        return struct.unpack("=d", raw.read(8))[0]


assert __debug__
old, new = map(Path, sys.argv[1:])
print("split step row axis cpp before after delta_after")
for line in Path("difference-before.tsv").read_text().splitlines()[1:]:
    values = line.split()
    pos = tuple(map(int, values[:4]))
    cpp, before = map(float, values[4:6])
    assert sample(old, *pos, "ap2") == sample(new, *pos, "ap2") == cpp
    assert sample(old, *pos, "rs") == before
    after = sample(new, *pos, "rs")
    assert f"{before:.6f}" != f"{cpp:.6f}" == f"{after:.6f}"
    print(*pos, cpp, before, after, cpp - after)
