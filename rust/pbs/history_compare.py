"""Isolate 200-step differences around #172 and independently read all four PSF segments."""
import csv
import hashlib
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import subprocess
import sys

from psf_compare import inspect, runs


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def table(path, names, rows):
    with path.open("w") as f:
        writer = csv.writer(f, delimiter="\t", lineterminator="\n")
        writer.writerow(names.split())
        writer.writerows(rows)
    print(path.name, len(rows))


def contacts(path):
    lines = path.read_text().splitlines()
    assert lines[0].split()[:2] == ["NERDSS-RS", "6"]
    _, _, particles, _, _, links, *_ = map(int, lines[1].split())
    offset = 3 + particles + links
    header = lines[offset].split()
    count = int(header[-1])
    assert len(lines[offset + 1]) == particles
    records = {}
    for row in lines[offset + 2:offset + 2 + count]:
        a, x, b, y, d, r, value = row.split()
        key = tuple(map(int, (a, x, b, y)))
        assert key not in records and float(value) > 0
        records[key] = d, r, value
    assert len(records) == count
    rest = (lines[1:offset], header[:-1], lines[offset + 1], lines[offset + 2 + count:])
    return records, rest


def delta(path, baseline):
    new, state = contacts(path)
    old, previous = contacts(baseline)
    assert state == previous, path
    changes = []
    for key in sorted(old.keys() | new.keys()):
        if old.get(key) == new.get(key):
            continue
        record = new.get(key, old.get(key))
        if key in new and key in old:
            assert new[key][:2] == old[key][:2], (path, key)
        changes.append([*key, *record[:2], old[key][2] if key in old else "-",
                        new[key][2] if key in new else "-"])
    return changes


def compare(current, previous, out):
    actual, original = runs(current), runs(previous)
    psf, weights, segments, changed = [], [], [], []
    samples = []
    for i, ((name, seed, after), (other, s, before)) in enumerate(zip(actual, original)):
        assert (name, seed) == (other, s)
        case = i % 23 + 1
        base = Path("seed-" + seed) / str(case)
        assert digest(current/base/"full/restart.rsdat") == after
        assert digest(previous/base/"full/restart.rsdat") == before
        if after != before:
            changed.append((name, seed, case, base, before, after))
        for label in ("full", "first", "last", "readback"):
            where, old = current/base/label, previous/base/label
            psf.append([name, seed, label, *inspect(where, old)])
            files = {p.name for p in where.iterdir() if p.is_file()}
            assert files == {p.name for p in old.iterdir() if p.is_file()}
            checked = sorted(files - {"restart.rsdat", "system.psf"})
            assert {"final_coords.xyz", "copy_numbers_time.dat", "trajectory.xyz"} <= set(checked)
            for f in checked:
                assert (where/f).read_bytes() == (old/f).read_bytes(), (name, seed, label, f)
            a, b = where/"restart.rsdat", old/"restart.rsdat"
            rows = [] if digest(a) == digest(b) else delta(a, b)
            assert bool(rows) == (digest(a) != digest(b))
            if rows and label in ("full", "first"):
                samples.append((name, seed, case, label, digest(b), digest(a)))
            weights.extend([[name, seed, label, *r] for r in rows])
            segments.append([name, seed, label, len(checked), digest(b), digest(a), len(rows)])
    table(out/"psf.tsv", "input seed segment molecules complexes atoms bonds", psf)
    table(out/"segments.tsv", "input seed segment files_equal baseline candidate weights", segments)
    table(out/"weights.tsv", "input seed segment a site_a b site_b mobility distance old new", weights)
    assert {(case, seed) for _, seed, case, *_ in changed} == {(10,"1"), (10,"123"), (21,"123"), (21,"4096")}
    candidates = list(current.glob("package/*/bin/nerdss-rs"))
    assert len(candidates) == 1

    def replay(entry):
        name, seed, case, label, before, after = entry
        base = Path("seed-" + seed) / str(case)
        end = "200" if label == "full" else "97"
        d = out/f"case-{case}-{seed}-{label}"
        d.mkdir()
        inp = current/"source/sample_inputs/VALIDATE_SUITE"/name
        def run(exe, folder, *options):
            with (d/(folder+".log")).open("w") as log:
                subprocess.run([exe, "-f", inp, "--out", d/folder, *options], cwd=d,
                               stdout=log, stderr=subprocess.STDOUT, check=True, timeout=240)
            return digest(d/folder/"restart.rsdat")
        old, new = [run(out/tag/"release/nerdss-rs", tag, "-s", seed, "--until", end)
                    for tag in ("parent", "changed")]
        print(name, seed, "parent=old", old == before, "#172=current", new == after)
        direct = run(candidates[0], "direct", "-s", seed, "--until", "400")
        tails = [run(candidates[0], key, "-r", job/base/label/"restart.rsdat", "--until", "400")
                 for key, job in [("from_old", previous), ("from_new", current)]]
        return [name, seed, before, old, new, after, direct, *tails, end]

    with ThreadPoolExecutor(max_workers=4) as pool:
        replays = list(pool.map(replay, samples))
    table(out/"pivots.tsv", "input seed baseline parent changed candidate direct400 old400 new400 split", replays)
    for row in replays:
        assert row[2] == row[3] and row[4] == row[5] and row[6] == row[8], row
    print("400-step historical restart matches", sum(row[6] == row[7] for row in replays))


if __name__ == "__main__":
    compare(*map(Path, sys.argv[1:]))
