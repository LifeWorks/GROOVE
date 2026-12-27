"""Run the pinned equal-volume sphere without an implicit lipid."""
import collections
import csv
import math
import statistics
from runner import CPP, RUN, invoke

fixture = RUN / "upstream/benchmarks/nerdss_optimized/regression/sphere_no_implicit_lipid"
files = {p.name:p.read_bytes() for p in [fixture/"parms.inp", *sorted(fixture.glob("*.mol"))]}
assert len(files) == 4
assert b"nItr = 8000" in files["parms.inp"] and b"sphereR = 73.46" in files["parms.inp"]

def read(path, sep=","):
    return list(csv.reader((line.rstrip() for line in path.read_text().splitlines()), delimiter=sep))

def check(label, exe, options):
    data = invoke(label, exe, *options, "-f", "parms.inp", "-s", 20260810,
                  inputs=files, timeout=450) / "DATA"
    for frame in ("initial", "final"):
        lines = (data / (frame+"_crds.xyz" if frame == "initial" else "final_coords.xyz")).read_text().splitlines()
        assert int(lines[0]) == len(lines)-2 == 900
        species = collections.Counter()
        radii = []
        for line in lines[2:]:
            t, x, y, z = line.split()
            species[t] += 1
            r = math.hypot(float(x), float(y), float(z))
            assert r <= 73.46, (label, frame, line, r)
            radii.append(r)
        assert species == dict.fromkeys("ABC", 300), species
        print("PASS", label, frame, "points", len(radii), "max", max(radii), "median", statistics.median(radii))

    header, *counts = read(data / "copy_numbers_time.dat")
    titles, *pairs = read(data / "bound_pair_time.dat", "\t")
    assert len(counts) == len(pairs) == 9
    assert len(header) == 10 and titles[1:4] == ["'A,B'", "'A,C'", "'B,C'"]
    series = []
    for i, (row, bound) in enumerate(zip(counts, pairs)):
        assert row[0] == bound[0]
        assert abs(float(row[0])-min(1000*i, 7999)*3e-7) < 1e-12, row[0]
        a1,a2,b1,b2,c1,c2,ab,ac,cb = map(int, row[1:])
        assert [a1+ab, b2+ab, a2+ac, c1+ac, c2+cb, b1+cb] == [100]*6, row
        assert [ab,ac,cb] == list(map(int, bound[1:4])), (row, bound)
        series.append(ab+ac+cb)
    assert series[0] == 0 and max(series) > 0
    print("PASS", label, "six conserved site totals and three pair columns", series)
    return header

reference = check("optimized", CPP, [])
assert reference == check("rust", RUN/"cargo/release/nerdss-rs", ["--nerdss-1.4"])
print("MATCH original 8000-step input, all headers and scheduled frames")
