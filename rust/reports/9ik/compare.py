"""Paired rigid competition. See protocol.md for the preregistered intervals."""
import csv
import gzip
import math
from pathlib import Path
import statistics
import struct
import sys

labels = [f"{when}_{kind}" for when in ("first", "mean", "last") for kind in ("AB", "AC")]
labels += ["dimers_0", "dimers_1", "dimers_2", "associations", "msd_A", "msd_B", "msd_C"]


def prepare(dest):
    base = Path("rust/tests/fixtures/trimers")
    source = (base / "shared-cycle.inp").read_text()
    for kind in "ABC":
        assert source.count(f"{kind} : 1") == 1
        source = source.replace(f"{kind} : 1", f"{kind} : 2")
    assert source.count("offRatekb = 1e9") == 2
    source = source.replace("offRatekb = 1e9", "offRatekb = 2000000")
    (dest / "rigid.inp").write_text(source)
    lines = (base / "shared-both.txt").read_text().splitlines()
    assert len(lines) == 3
    with (dest / "coords").open("w") as out:
        for i, line in enumerate(lines):
            x, y, z = map(float, line[30:].split())
            for j, shift in enumerate((-75, 75)):
                index = 2 * i + j + 1
                print(f"ATOM  {index:5d}{line[11:22]}{index:4d}    {x+shift:8.3f}{y-1:8.3f}{z+shift:8.3f}", file=out)


def outcomes(raw):
    assert len(raw) == 27 and min(raw) >= 0
    occupancy = [raw[i:i+2] for i in range(0, 20, 2)]
    assert max(map(sum, occupancy)) <= 2
    minimum = sum(max(0, a-b) for a, b in zip(raw[:20], [0, 0]+raw[:18]))
    assert minimum <= raw[20] <= 20
    last = sum(occupancy[-1])
    squared = [struct.unpack("<d", x.to_bytes(8, "little"))[0] for x in raw[21:]]
    assert all(x >= 0 and math.isfinite(x) for x in squared)
    means = [sum(xs)/10 for xs in zip(*occupancy)]
    return ([x/2 for x in [*occupancy[0], *means, *occupancy[-1]]] +
            [int(last == n) for n in range(3)] + [raw[20]/2] +
            [(squared[i]+squared[i+1])/(2*6*22*3) for i in (0, 2, 4)])


def compare(path):
    first, second = [], []
    opener = gzip.open if path.suffix == ".gz" else open
    with opener(path, "rt") as file:
        for seed, words in enumerate(csv.reader(file, delimiter="\t"), 20001):
            key, *values = map(int, words)
            assert key == seed and len(values) == 64
            assert values[54] == 2 and all(1 <= r <= 6 for r in values[54:])
            first.append(outcomes(values[:27]))
            second.append(outcomes(values[27:54]))
    assert len(first) == len(second) == 8192
    print("metric\tserial\tdistributed\tdelta\tlower\tupper\tmargin\tpass")
    passed = True
    for name, serial, parallel in zip(labels, zip(*first), zip(*second)):
        differences = [b-a for a, b in zip(serial, parallel)]
        delta = statistics.mean(differences)
        width = 3*statistics.stdev(differences)/math.sqrt(8192)
        margin = .12 if name == "associations" else .08 if name.startswith("msd_") else .06
        accept = abs(delta) + width < margin
        values = [statistics.mean(serial), statistics.mean(parallel), delta, delta-width, delta+width, margin]
        print(name, *(f"{x:.9f}" for x in values), int(accept), sep="\t")
        passed &= accept
    if not passed:
        raise SystemExit("rigid equivalence not established")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    if sys.argv[1] == "prepare":
        prepare(Path(sys.argv[2]))
    else:
        compare(Path(sys.argv[1]))
