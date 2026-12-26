"""Replay the P0 secondary split iterations without launching simulations."""
import csv
from hashlib import sha256
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "9va"))
from inputs import BLOCKED, FILES, SHORT, rows, secondary_windows

JOB = "373683"
DIGEST = "ade71ecaaf8040d04b6a66bbb93964a208473953ce651d0a9bd097c32c9111e9"
FIELDS = ["index", "input", "base_step", "split_step", "format", "checksum", "advances"]


def checkpoint(path):
    # These layouts all put the iteration immediately after the fingerprint.
    with path.open() as stream:
        kind, version, checksum = stream.readline().split()
        assert kind == "NERDSS-RS" and int(version) in {
            4, 5, 7, 8, 9, 10, 11, 14, 15, 16, 17, 18, 19, 20, 21, 22, 43,
        }
        return stream.readline().split()[1], version, checksum


def capture(entries, root, target):
    assert root.name == JOB + ".bcm11"
    assert (root / "results.tsv").read_bytes() == (FILES / "secondary.tsv").read_bytes()
    log = (root / "job.log").read_text().splitlines()
    assert "Testing 7a1c86ea24b90a72f7442249af3c839e76d18c6e" in log
    assert log[-2:] == ["cases=68 passed=66 blocked=2", "exit=0"]
    with target.open("x") as stream:
        writer = csv.writer(stream, delimiter="\t", lineterminator="\n")
        writer.writerow(FIELDS)
        for index, r in enumerate(entries, 1):
            path = root / "results" / str(index)
            line = (path / "run.log").read_text().splitlines()[-1]
            assert line == r["result"] and f'{index} {r["input"]} 0 {line}' in log
            first, base = path / "first.rsdat", path / "base.rsdat"
            assert first.exists() == (r["mode"] not in BLOCKED)
            assert base.exists() == (r["mode"] == "add")
            start = checkpoint(base)[0] if base.exists() else "-"
            split, version, checksum = checkpoint(first) if first.exists() else ("-", "-", "-")
            advances = line.split()[1].split("=")[1] if first.exists() else "0"
            writer.writerow([index, r["input"], start, split, version, checksum, advances])


def check(entries, target):
    windows = secondary_windows(entries)
    with target.open() as stream:
        table = list(csv.DictReader(stream, delimiter="\t"))
    assert len(table) == len(entries) == 68
    for i, (entry, obs) in enumerate(zip(entries, table), 1):
        name = entry["input"]
        assert (obs["index"], obs["input"]) == (str(i), name)
        start, split, end, advances = windows[name]
        assert obs["base_step"] == (str(start) if entry["mode"] == "add" else "-")
        assert obs["split_step"] == str(split) and int(obs["advances"]) == advances
        if advances:
            assert int(obs["split_step"]) + 1 == end
            assert int(obs["format"]) > 0 and len(obs["checksum"]) == 16
        else:
            assert obs["format"] == obs["checksum"] == "-"
    print("P0 68 results, 66 split headers, 5 base headers, 65 two-step runs, 1 one-step run, 2 blocked")


def test_rejections(entries):
    short = next(i for i, e in enumerate(entries) if e["input"] == SHORT)
    regular = next(i for i, e in enumerate(entries) if e["result"].startswith("passed steps=2"))
    for changes in ({short: 2}, {regular: 1}, {short: 2, regular: 1}):
        altered = [row.copy() for row in entries]
        for i, n in changes.items():
            fields = altered[i]["result"].split()
            fields[1] = f"steps={n}"
            altered[i]["result"] = " ".join(fields)
        try:
            secondary_windows(altered)
        except AssertionError:
            continue
        raise AssertionError("accepted a misreported duration")
    print("Three incorrect duration summaries rejected, including a count-preserving swap")


if __name__ == "__main__":
    assert __debug__ and len(sys.argv) in (1, 3)
    assert sha256((FILES / "secondary.tsv").read_bytes()).hexdigest() == DIGEST
    entries = rows("secondary")
    output = HERE / "windows.tsv"
    if len(sys.argv) == 3:
        output = Path(sys.argv[2])
        capture(entries, Path(sys.argv[1]), output)
    check(entries, output)
    test_rejections(entries)
