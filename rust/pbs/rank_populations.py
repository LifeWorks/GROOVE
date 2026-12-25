"""Preserve sparse point IDs and named totals when changing the random stream."""
import csv
from itertools import product
from pathlib import Path
import shutil

from rank_regions import ROOT, invoke, table, merged, digest

CASES = {
    "renew": ("A:4(x~L),4(x~H)\nB:12", """A(x~H) -> NULL
rate=1e10
observeLabel=a
B(x) -> NULL
rate=1e10
observeLabel=b
A(x~L) -> A(x~L) + B(x)
rate=1e10
creationRadius=1.75
observeLabel=b"""),
    "partial": ("A:4(x~L),4(x~H)\nB:12", """A(x~H) -> NULL
rate=3000000
observeLabel=lost
B(x) -> NULL
rate=5000000
observeLabel=lost
A(x~L) -> A(x~L) + B(x)
rate=4000000
creationRadius=1.75
observeLabel=made"""),
    "immigrate": ("B:3", """B(x) -> NULL
rate=5000000
observeLabel=b
NULL -> B(x)
rate=5000
observeLabel=b"""),
    "empty": ("A:3(x~L)\nB:0", """A(x~L) -> NULL
rate=1e10
observeLabel=lost"""),
}


def prepare(folder, name):
    folder.mkdir()
    for m in ("A.mol", "B.mol"):
        shutil.copyfile(Path("rust/tests/fixtures/point_types")/m, folder/m)
    copies, rules = CASES[name]
    (folder/"model.inp").write_text(f"""start parameters
nItr=9
timeStep=0.1
timeWrite=1
trajWrite=1
restartWrite=1
assocDissocWrite=true
end parameters
start boundaries
WaterBox=[20,20,20]
end boundaries
start molecules
{copies}
end molecules
start reactions
{rules}
end reactions
""")


def decode(serial, native, step):
    extension = next(line for line in serial.splitlines() if " RX1 " in line).split(" RX1 ", 1)[1]
    checksum, body = extension.split(" ", 1)
    assert checksum.isdecimal()
    rx = body.split()
    lines = native.splitlines()
    _, saved, live, _, allocated, _ = map(int, lines[1].split())
    assert [saved, allocated, live] == list(map(int, rx[:3])) and saved == step
    points = {}
    for line in lines[3:3+live]:
        who, kind, x, y, z, dx, dy, dz, state = line.split()
        assert dx == dy == dz == "0"
        points[int(who)] = (kind, x, y, z, state)
    assert points.keys() == set(map(int, rx[3:3+live])) and len(points) == live
    return points, allocated


def initial(folder, seed, step):
    path = invoke(folder, "serial", ["-s", str(seed), "--export-cpp"], step)
    points, allocated = decode((path/"restart.dat").read_text(), (path/"restart.rsdat").read_text(), step)
    first = []
    for stem in ("copy_numbers", "observables"):
        with (path/(stem+"_time.dat")).open() as f:
            first.append(list(csv.reader(f))[-1])
    return points, allocated, first


def ids(events, key):
    result = [int(i) for r in events for i in r[key].split(",") if i != "-"]
    assert len(result) == len(set(result))
    return set(result)


def inspect(path, seed, n, start, end):
    tables = [list(csv.reader(merged(mode, *(path/f"DATA/{name}_time_{r}.dat" for r in range(n)))))
              for mode, name in (("counts", "copy_numbers"), ("observables", "observables"))]
    counts, obs = (data[1:] for data in tables)
    assert len(counts) == len(obs) == end-start+1
    points = {t: {} for t in range(start, end+1)}
    for row in csv.DictReader(merged("domains", "--ranks", n, path), delimiter="\t"):
        frame, who = points[int(row["step"])], int(row["id"])
        assert who not in frame and row["partner"] == "-"
        frame[who] = (row["kind"], row["x"], row["y"], row["z"], row.get("state", "0"))
    events = [table(path/f"events-{r}.tsv") for r in range(n)]
    assert all(len(rows) == end-start+1 for rows in events)
    records = {}
    for j, (t, frame) in enumerate(points.items()):
        rows = [part[j] for part in events]
        assert all(int(r["step"]) == t for r in rows)
        assert sum(int(r["particles"]) for r in rows) == len(frame) == sum(map(int, counts[j][1:]))
        assert abs(float(counts[j][0])-t*1e-7) < 1e-15 and obs[j][0] == counts[j][0]
        allocated = int(rows[0]["allocated"])
        assert all(int(r["allocated"]) == allocated for r in rows)
        manifest = path/f"restart-{t}/manifest"
        if t > start or t == end:
            header = manifest.read_text().splitlines()[0].split()
            assert header[0] == "NRDM4" and list(map(int, header[2:])) == [t, seed, n, allocated, len(frame)]
        else:
            assert not manifest.exists()
        born, died = ids(rows, "created_ids"), ids(rows, "removed_ids")
        if t == start:
            assert not born and not died
        else:
            old = points[t-1]
            assert died == old.keys()-frame.keys()
            assert born == frame.keys()-old.keys() == set(range(records[t-1][1], allocated))
        records[t] = frame, allocated, [counts[j], obs[j]], born, died
    return records


def hashes(frames):
    poses, totals, counters = [], [], []
    for t, (points, allocated, counts, _, _) in frames.items():
        poses += ["\t".join([str(t), str(i), *points[i]]) for i in sorted(points)]
        totals.append(",".join(counts[0]))
        counters.append(",".join(counts[1]))
    return digest(poses), digest(totals), digest(counters)


def run(case, seed, k, writer, history):
    folder = ROOT/f"{case}-{seed}-{k}"
    prepare(folder, case)
    incoming = initial(folder, seed, k)
    cut = (k+8)//2
    native = ["--import-native", "serial/restart.rsdat", "-s", str(seed)]
    serial = ["--import-cpp", "serial/restart.dat", "-s", str(seed)]
    resume = ["-r", f"four/restart-{cut}/manifest"]
    direct = {}
    for name, n, threads, start, args in (("one", 1, 1, k, native), ("four", 4, 1, k, native),
                                          ("text", 2, 2, k, serial), ("same", 4, 1, cut, resume),
                                          ("changed", 2, 2, cut, resume)):
        dest = invoke(folder, name, args, 8, n, threads, n == 4)
        records = inspect(dest, seed, n, start, 8)
        if name == "one":
            direct = records
            assert direct[k][:3] == incoming, (folder, direct[k][:3], incoming)
            for t, (frame, cursor, totals, born, died) in records.items():
                history.writerow([case, seed, k, t, len(frame), cursor, len(born), len(died),
                                  ",".join(totals[0][1:]), ",".join(totals[1][1:]),
                                  ",".join(map(str, sorted(frame))) or "-"])
        for t, value in records.items():
            assert value[:3] == direct[t][:3], (folder, name, t)
            if t != start:
                assert value == direct[t]
        writer.writerow([case, seed, k, name, n, threads, start, 8, len(records), *hashes(records)])
    print(case, seed, k, cut, len(direct[k][0]), direct[k][1], len(direct[8][0]), direct[8][1])


def main():
    with (ROOT/"origins.tsv").open("w") as f, (ROOT/"populations.tsv").open("w") as g:
        writer = csv.writer(f, delimiter="\t", lineterminator="\n")
        history = csv.writer(g, delimiter="\t", lineterminator="\n")
        writer.writerow("case seed cut part ranks threads start end frames poses counts observations".split())
        history.writerow("case seed cut step live next_id born removed copies observations ids".split())
        for case, seed, k in product(CASES, (1, 17, 123), (1, 3, 6)):
            run(case, seed, k, writer, history)
            f.flush()
            g.flush()


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main()
