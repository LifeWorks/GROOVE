"""Replay frozen step-three returns, integrating only missing C++ lookup rows."""
from concurrent.futures import ThreadPoolExecutor, as_completed
import csv
from hashlib import sha256
import io
import math
import os
from pathlib import Path
import subprocess
import sys
from threading import Lock
from zipfile import ZipFile

import plane_cached as cache
from site_switch import root
from plane_replay import sha

archive = Path("rust/reports/9jo")
saved = root/"cache"
report_lock = Lock()


def progress(*fields):
    with report_lock:
        print(*fields, flush=True)


def table(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def setup():
    cache.build(demand=True)
    saved.mkdir()
    known = {}
    for line in (root/"rows.tsv").read_text().splitlines():
        k, index, radius, value = line.split()
        known[float(k), int(index)] = (float(radius), float(value))
    assert len(known) == 708
    if "RECOVER" in os.environ:
        source = Path(os.environ["RECOVER"])
        assert sha(root/"rows.tsv") == sha(source/"rows.tsv")
        assert sha(root/"manifest.sha256") == sha(source/"manifest.sha256")
        for path in sorted((source/"cache").glob("*.tsv")):
            i, r, p = path.read_text().split()
            assert int(i) == int(path.stem) and (250000, int(i)) not in known
            assert float(r) == known[2500000, int(i)][0] and math.isfinite(float(p))
            (saved/path.name).write_bytes(path.read_bytes())
        print("Recovered", len(list(saved.glob("*.tsv"))), "completed requests")


def read_counts(data):
    return [(float(row[0]), *map(int, row[1:])) for row in list(csv.reader(io.StringIO(data.decode())))[1:]]


def simulate(row):
    name = row["case"]
    seed = name.split("-")[2]
    folder = root/name
    folder.mkdir()
    with ZipFile(archive/"returns.zip") as inputs:
        for key, column in (("restart.dat", "restart"), ("rng_state", "generator")):
            raw = inputs.read(name+"/"+key)
            assert sha256(raw).hexdigest() == row[column]
            (folder/key).write_bytes(raw)
    progress("Begin", name, row["missing"])
    with (folder/"return.log").open("w") as output:
        code = subprocess.run([cache.lookup, "-r", "restart.dat", "-s", seed], cwd=folder,
                              stdout=output, stderr=output).returncode
    assert code == 0, (name, code)
    with ZipFile(archive/"returns.zip") as inputs:
        actual = cache.counts(folder/"DATA")
        if len(actual) == 9:
            assert actual[-1] == actual[-2]
            actual.pop()
        matched = actual == read_counts(inputs.read(name+"/counts.csv"))
        xyz = sha(folder/"DATA/final_coords.xyz")
        streams = [int(cache.stream(folder, t) == inputs.read(f"{name}/rng_state{t}")[:4996])
                   for t in range(4, 11)]
    lines = [line.split() for line in (folder/"requests.tsv").read_text().splitlines()]
    assert lines and len(lines) % 2 == 0 and all(item[3] != "missing" for item in lines)
    report = [name, len(lines), int(matched), int(xyz == row["xyz"]), *streams, xyz]
    progress("End", *report[:-1])
    return report


def test():
    os.environ["GROOVE_ROWS"] = str(root/"rows.tsv")
    os.environ["GROOVE_CACHE"] = str(saved)
    cases = [r for r in table(archive/"parents.tsv") if r["case"].startswith("original-")]
    assert len(cases) == 16
    # Start a distinct seed on each worker, with duplicate edit orders last.
    cases.sort(key=lambda row: (row["case"].endswith("add-first"), row["case"].split("-")[1]))
    columns = "case calls counts final_xyz mt4 mt5 mt6 mt7 mt8 mt9 mt10 xyz".split()
    good = {}
    errors = []
    with (root/"finished.tsv").open("w") as log, ThreadPoolExecutor(max_workers=4) as executor:
        writer = csv.writer(log, delimiter="\t", lineterminator="\n")
        writer.writerow(columns)
        work = {executor.submit(simulate, row): row["case"] for row in cases}
        for future in as_completed(work):
            name = work[future]
            try:
                report = future.result()
            except Exception as exc:
                progress("Failed", name, repr(exc))
                errors.append(name)
                continue
            writer.writerow(report)
            log.flush()
            good[name] = report
    with (root/"results.tsv").open("w") as f:
        writer = csv.writer(f, delimiter="\t", lineterminator="\n")
        writer.writerow(columns)
        writer.writerows(good[k] for k in sorted(good))
    assert not errors, errors
    assert all(all(row[2:-1]) for row in good.values()), "return differs"


if __name__ == "__main__":
    if not __debug__ or sys.argv[1:] not in (["prepare"], ["test"]):
        raise SystemExit("choose prepare or test")
    (setup if sys.argv[1] == "prepare" else test)()
