"""Validate frozen G2 results including the acceptance model's file hashes."""
import csv
from collections import defaultdict
from hashlib import sha256
from pathlib import Path
from statistics import median
import os
import shutil
import sys


def table(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def summarize(path, large=False):
    modes = ("serial", "rayon4", "rayon16", "rayon32", "cuda")
    groups = defaultdict(list)
    for row in table(path / "runs.tsv"):
        groups[row["case"], int(row["sites"]), row["mode"]].append(row)
    cases = [(label, n) for label in ("sparse", "dense") for n in (10000, 100000, 1000000)]
    if large:
        cases = [("binding", 100000)]
    else:
        cases.append(("binding", 2000))
    metrics = ("wall_ns", "prepare_ns", "upload_ns", "sort_ns", "enumerate_ns", "download_ns")
    yield ["case", "sites", "serial_ms", "rayon4_ms", "rayon16_ms", "rayon32_ms", "cuda_ms",
           "best_cpu", "best_cpu_over_cuda", "candidates", "prepare_ms", "upload_ms", "sort_ms",
           "enumerate_ms", "download_ms"]
    for case, n in cases:
        durations = {}
        for mode in modes:
            rows = groups.pop((case, n, mode))
            assert [int(row["rep"]) for row in rows] == [0, 1, 2, 3]
            batches = (128 if large else 3998 if case == "binding" else 1) if mode == "cuda" else 0
            assert all(int(row["batches"]) == batches for row in rows)
            assert len({row["candidates"] for row in rows}) == 1
            assert all(0 <= sum(int(row[k]) for k in metrics[1:]) <= int(row["wall_ns"]) for row in rows)
            values = [median(int(row[k]) for row in rows[1:])/1e6 for k in metrics]
            durations[mode] = values[0]
        best = min(modes[:-1], key=durations.get)
        yield [case, n, *durations.values(), best, durations[best]/durations["cuda"],
               rows[0]["candidates"], *values[1:]]
    assert not groups


def check_outputs(large):
    if large:
        serial = Path("runs/serial-0")
        expected = {str(p.relative_to(serial)): sha256(p.read_bytes()).hexdigest()
                    for p in serial.rglob("*") if p.is_file()}
        assert len(expected) >= 10
        counts = (serial / "copy_numbers_time.dat").read_text().splitlines()
        assert int(counts[-1].split(",")[-1]) > 0
    else:
        expected = {row["file"]: row["rust_sha256"] for row in table(Path("source/rust/reports/9ach/files.tsv"))
                    if row["case"] == "pair"}
        assert len(expected) == 12
    with Path("files.tsv").open("w") as output:
        print("file", "sha256", sep="\t", file=output)
        for filename, digest in sorted(expected.items()):
            print(filename, digest, sep="\t", file=output)
    with Path("outputs.tsv").open("w") as f:
        print("run", "files", "restart_sha256", sep="\t", file=f)
        paths = sorted(Path("runs").iterdir())
        assert len(paths) == 20
        for directory in paths:
            actual = {str(p.relative_to(directory)): sha256(p.read_bytes()).hexdigest()
                      for p in directory.rglob("*") if p.is_file()}
            assert actual == expected, (directory, [p for p in set(actual)|set(expected)
                                                    if actual.get(p) != expected.get(p)])
            print(directory.name, len(actual), actual["restart.rsdat"], sep="\t", file=f)


if __name__ == "__main__":
    large = os.environ.get("G2_LARGE") == "1"
    if sys.argv[1] == "prepare":
        import acceptance_speed
        if not large:
            acceptance_speed.prepare_inputs()
        else:
            # Replay the 100,000-site, 64-step scale case from scaling_profile.pbs.
            original = Path("source/sample_inputs/VALIDATE_SUITE") / acceptance_speed.cases["pair"][0]
            dest = Path("inputs/pair")
            dest.mkdir(parents=True)
            for mol in ("A.mol", "R.mol"):
                shutil.copyfile(original.parent / mol, dest / mol)
            text = original.read_text()
            assert text.count(" : 1000") == 2 and text.count("939.993") == 3
            width = 939.993*(100000/2000)**(1/3)
            (dest / "model.inp").write_text(text.replace(" : 1000", " : 50000").replace("939.993", str(width)))
    else:
        assert sys.argv[1] == "check"
        check_outputs(large)
        with Path("summary.tsv").open("w") as f:
            csv.writer(f, delimiter="\t", lineterminator="\n").writerows(summarize(Path.cwd(), large))
