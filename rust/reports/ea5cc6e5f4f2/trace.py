"""Extract the two local forks from the retained v16 diagnostic run."""
from pathlib import Path
import sys

case = Path(sys.argv[1]) / "989:160:185"
print("engine step slot cursor count partners")
for engine in ("cpp", "rs"):
    seen = []
    with (case / (engine + ".log")).open("rb") as f:
        for line in f:
            if not line.startswith(b"visit "):
                continue
            _, slot, cursor, n, *partners = line.split()
            if int(slot) in (20830, 20831, 21530):
                assert int(n) == len(partners)
                seen.append(int(slot))
                print(engine, 184, *map(int, (slot, cursor, n, *partners)))
    assert seen == [20830, 20831, 21530]

print("step weight survival distance")
for step in (166, 167, 168, 180):
    with (case / "RESTARTS" / f"restart{step}.dat").open("rb") as f:
        next(line for line in f if line.startswith(b"20543 0 4359 1 "))
        record = [next(f).split() for _ in range(17)]
        assert [row[1] for row in record[-6:-3]] == [b"21592", b"1", b"3"]
        assert all(row[0] == b"1" for row in record[-6:])
        print(step, *[float(row[1]) for row in record[-3:]])
