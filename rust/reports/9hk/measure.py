"""Reopen the serial files and each deterministic worker segment for point edits."""
from collections import defaultdict
import csv
from io import StringIO
from pathlib import Path
import sys

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parents[1] / "pbs"))
from point_workers import fingerprint, signature, restart, layouts

solver = "24b198b7c511a5b072802cc7c80bf42ccaa74e0e"
driver = "1aa6f2372b957bdb4ab33852e951d5a8d8ce25b3"
jobs = {"box": 318884, "sphere": 318885}
keys = ("shape", "case", "seed", "schedule")
physical = ("rng_state", "trajectory.xyz", "final_coords.xyz", "copy_numbers_time.dat", "observables_time.dat")


def read(path, delim="\t"):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter=delim))


def status(folder):
    lines = (folder / restart).read_text().splitlines()
    assert lines[0].split()[1] == "38"
    _, version, step, n, _, allocated, *_ = map(int, lines[1].split())
    live = [tuple(map(int, r.split()[:2])) for r in lines[3:3+n]]
    assert [i for i, _ in live] == sorted({i for i, _ in live})
    assert all(i < allocated for i, _ in live)
    return version, step, allocated, live


def verify_counts(folder, key):
    events = []
    prev = None
    for name, step, batches in (("base", 3, 0), ("mid", 5, 1), ("direct", 10, 2)):
        extra = batches if key[3] == "add" else 0
        path = folder / name
        version, actual, allocated, live = status(path)
        assert actual == step and version == (4 if step == 3 else 13)
        counts = read(path/"copy_numbers_time.dat", ",")
        obs = read(path/"observables_time.dat", ",")
        if step == 3:
            initial = counts.pop(0)
            assert initial["Time (s)"] == "0" and initial["RNA(a)"] == "0"
        assert len(counts) == len(obs) == {3: 3, 5: 3, 10: 6}[step]
        for r, lab in zip(counts, obs):
            assert r["Time (s)"] == lab["Time (s)"]
            made, lost = int(lab["made"]), -int(lab["lost"])
            assert made - lost == int(r["RNA(a)"]) >= 0
            assert int(r["A(a)"]) == int(r["R(r)"]) == 1-int(r["A(a!1).R(r!1)"])
            if extra:
                assert int(r["C(r)"])+int(r.get("C(r!1).D(r!1)", 0)) == 12
                if extra == 2:
                    assert int(r["C(r)"]) == int(r["D(r)"])
            if prev is not None:
                if prev[0] == lab["Time (s)"]:
                    assert prev[1:] == (made, lost)
                else:
                    assert 0 <= made-prev[1] <= 1 and lost >= prev[2]
            prev = lab["Time (s)"], made, lost
        assert allocated == made+2+extra*12
        assert len(live) == allocated-lost
        assert live[:2] == [(0, 0), (1, 1)]
        assert sum(kind==2 for _, kind in live) == made-lost
        events.extend((made, lost))
    return events


def plan(n):
    yield "base", "serial", 3, 0, "-"
    yield "initial", "mpi", 3, 0, "base"
    yield "mid", "serial", 5, n//2, "-"
    for i, engine in enumerate(("rayon", "local", "mpi", "hybrid")[:n]):
        if i == n//2:
            yield "between", "hybrid", 5, i, "mid"
        step = 3 if i < n//2 else 5
        yield f"edit{i}", "serial", step, i+1, "-"
        yield f"stage{i}", engine, step, i+1, f"edit{i}"
    yield "direct", "serial", 10, n, "-"
    for engine in ("rayon", "mpi", "local", "hybrid"):
        yield "full_"+engine, engine, 10, n, "direct"
    yield "later", "serial", 7, n, "-"
    yield "cut", "local", 7, n, "later"
    yield "tail", "serial", 10, n, "-"
    yield "tail_threaded", "threaded", 10, n, "tail"
    for label, end, count in (("before", 5, n//2), ("incoming", 10, n), ("marked", 10, n), ("restored", 10, n)):
        yield label, "serial", end, count, "-"
        yield label+"_hybrid", "hybrid", end, count, label


def summarize(folder, key, rows):
    layout = list(plan(4 if key[3]=="add" else 2))
    assert len(layout) == len(rows)
    outputs = {}
    total = paired = matched = 0
    for r, (name, engine, step, count, peer) in zip(rows, layout):
        assert (r["part"], r["engine"], r["reference"]) == (name, engine, peer)
        _, ranks, threads, local = layouts[engine]
        assert [int(r[k]) for k in ("ranks", "threads", "local", "step", "changes")] == [
            ranks, threads, int(local), step, count]
        files = fingerprint(folder / name)
        assert len(files) == int(r["files"]) and signature(files) == r["full_sha256"]
        assert files[restart] == r["restart_sha256"]
        outputs[name] = files
        total += len(files)
        if peer != "-":
            assert files == outputs[peer]
            paired += len(files)
            matched += 1
        if "restart.dat" in files:
            assert " RX1 " in (folder/name/"restart.dat").read_text()
    assert outputs["direct"][restart] == outputs["tail"][restart]
    for peer, label in (("before", "mid"), ("incoming", "direct"), ("marked", "direct"), ("restored", "tail")):
        assert all(outputs[peer][f] == outputs[label][f] for f in physical)
    events = verify_counts(folder, key)
    return [len(rows), matched, total, paired, *events, outputs["direct"][restart], signature(outputs["direct"])]


def table(root):
    text = StringIO()
    writer = csv.writer(text, delimiter="\t", lineterminator="\n")
    writer.writerow(("job", *keys, "segments", "matched", "files", "paired",
                     "born3", "lost3", "born5", "lost5", "born10", "lost10", "restart_sha256", "full_sha256"))
    for shape, job in jobs.items():
        base = root / f"{job}.bcm11"
        log = (base/"job.log").read_text().splitlines()
        assert log[:3] == ["Testing "+solver, "Driver "+driver, "Set population_"+shape] and log[-1] == "exit=0"
        groups = defaultdict(list)
        for row in read(base/"workers.tsv"):
            groups[tuple(row[k] for k in keys)].append(row)
        assert len(groups) == 24
        for key, items in groups.items():
            assert key[0] == shape
            writer.writerow([job, *key, *summarize(base/"-".join(key), key, items)])
    return text.getvalue()


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 3:
        raise SystemExit("measure.py PBS_ROOT DESTINATION")
    (Path(sys.argv[2])/"rates.tsv").write_text(table(Path(sys.argv[1])))
