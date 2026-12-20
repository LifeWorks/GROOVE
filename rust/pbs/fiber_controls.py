"""Reduce C++ PBS controls to numeric fixtures. Pass the PBS output directory."""
from pathlib import Path
import struct
import sys

root = Path(sys.argv[1])
print("rate seed step x1 x2 index fnv64 distance ka weight raw bound".replace(" ", "\t"))
for rate in ("1", "25", "988.19", "release", "area"):
    steps = 64 if rate in ("area", "release") else 20
    for seed in (1, 17, 123, 832):
        d = root / f"{rate}-{seed}"
        xyz = (d / "DATA/trajectory.xyz").read_text().splitlines()
        assert len(xyz) == (steps + 2) * 6 and xyz[-6:] == xyz[-12:-6]
        copies = (d / "DATA/copy_numbers_time.dat").read_text().splitlines()[1:]
        assert len(copies) == steps + 2
        trace = {}
        for line in (d / "trace").read_text().splitlines():
            _, step, *values = line.split()
            assert int(step) not in trace and len(values) == 4
            trace[int(step)] = values
        for step in range(1, steps + 1):
            n = step * 6
            assert xyz[n+1] == f"iteration: {step}"
            x = []
            for i in (n+2, n+4):
                assert xyz[i] == xyz[i+1]
                _, pos, y, z = xyz[i].split()
                assert float(y) == float(z) == 0.
                x.append(pos)
            state = (d / "RESTARTS" / f"rng_state{step}").read_bytes()
            assert len(state) == 5000
            cursor, = struct.unpack_from("<I", state, 4992)
            digest = 0xcbf29ce484222325
            for byte in state[:4996]:  # exclude padding after the cursor
                digest = ((digest ^ byte) * 0x100000001b3) % (1 << 64)
            _, a, b, bound = copies[step].split(",")
            assert a == b and int(a) + int(bound) == 1
            print(rate, seed, step, *x, cursor, digest, *trace.get(step, ["-"]*4), bound, sep="\t")
