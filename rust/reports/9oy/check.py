"""Verify the cross-layout comparisons for all usable 9ou rank origins."""
import csv
from itertools import product
from pathlib import Path

BASE = Path(__file__).resolve().parent
ENGINES = "serial rayon replica owner local resident hybrid block".split()
PARTS = ENGINES + "prefix pause suffix handoff export return".split()


def main():
    with (BASE/"rank_workers.tsv").open() as stream:
        records = list(csv.DictReader(stream, delimiter="\t"))
    modes = ("stock", "fast")
    assert [(r["mode"], int(r["step"]), r["part"]) for r in records] == list(
        product(modes, range(1, 12), PARTS))
    print("mode\tstarts\truns\tsame_tree\trows\tzero_steps\trng\tfinal_xyz\tnative\texport_native")
    for mode in modes:
        total = compared = samples = stationary = rng = coords = native = converted = 0
        for step in range(1, 12):
            cut = (11+step)//2
            rows = {r["part"]: r for r in records if r["mode"] == mode and int(r["step"]) == step}
            for i, part in enumerate(PARTS):
                row = rows[part]
                expected = ("serial" if i < 8 else ("prefix", "suffix", "export")[(i-8)//2])
                assert row["reference"] == expected and int(row["files"]) == 13
                if i < 8:
                    assert row["engine"] == part
                first, last = (step if i < 10 else cut, cut if expected == "prefix" else 11)
                assert (int(row["start"]), int(row["end"])) == (first, last)
                assert int(row["rows"]) == last-first+1
                assert all(row[k] == rows[expected][k] for k in ("tree", "rng", "native", "final"))
                if i >= 10:
                    assert row["rng"] == rows["serial"]["rng"]
                    rng += 1
                    coords += row["final"] == rows["serial"]["final"]
                    if i < 12:
                        assert row["native"] == rows["serial"]["native"]
                        native += 1
                    else:
                        converted += row["native"] == rows["serial"]["native"]
                total += 1
                compared += part != expected
                samples += int(row["rows"])
                stationary += first == last
        print(mode, 11, total, compared, samples, stationary, rng, coords, native, converted, sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main()
