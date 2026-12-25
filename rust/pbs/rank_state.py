"""Compare point states after a serial step with a new regional random stream."""
import csv
from pathlib import Path
import shutil
import struct
import sys

import domain_birth
import domain_contact
import domain_coupled
from rank_regions import ROOT, BIN, invoke, table, merged, digest

VARIANTS = {
    "contact": (domain_contact, domain_contact.cases),
    "release": (domain_coupled, ("cycle", "mixed", "shared")),
    "birth": (domain_birth, ("free", "bound", "cycle", "mixed", "shared")),
}


def snapshot(path, k, mode, case):
    lines = path.read_text().splitlines()
    version = int(lines[0].split()[1])
    head = list(map(int, lines[1].split()))
    assert version in (4, 30, 38)
    if version == 38:
        version = head.pop(1)
    fingerprint, step, live, _, cursor, links, _, _ = head
    assert step == k and (version == 30) == (mode == "contact")
    rows = iter(lines[3:])
    points, histories = {}, {}
    for _ in range(live):
        who, kind, x, y, z, dx, dy, dz, state = next(rows).split()
        assert float(dx) == float(dy) == float(dz) == 0
        points[int(who)] = int(kind), int(state), (float(x), float(y), float(z)), None
    for _ in range(links):
        a, left, b, right = map(int, next(rows).split())
        assert a < b and left == right == 0
        for i, j in [(a, b), (b, a)]:
            assert points[i][-1] is None
            points[i] = *points[i][:3], j
    for _ in range(int(next(rows))):
        fields = next(rows).split()
        src = int(fields.pop(0)) if mode == "contact" else None
        a, b, d, w = fields
        a, b = int(a), int(b)
        if src is not None:
            kind = int(case == "mirror")
            current = points[a if points[a][0] == kind else b][1]
            src = src+1 if src != current else 0
        histories[a, b] = float(d), float(w), points[b][1], src or 0
    labels = tuple(map(int, rows))
    return fingerprint, (points, cursor, histories, labels)


def read_save(path, t, n, fingerprint, seed, frame, mode):
    folder = path/f"restart-{t}"
    version, *values = (folder/"manifest").read_text().splitlines()[0].split()
    version = int(version[4:])
    assert version == {"release": 2, "contact": 3, "birth": 4}[mode]
    header = list(map(int, values))
    assert header[:4] == [fingerprint, t, seed, n]
    cursor, live = header[4:] if version == 4 else (len(frame), len(frame))
    assert live == len(frame)
    counters, histories, seen = None, {}, {}
    for rank in range(n):
        with (folder/f"rank-{rank}.bin").open("rb") as f:
            def read(fmt):
                layout = struct.Struct("<"+fmt)
                return layout.unpack(f.read(layout.size))

            assert f.read(5) == b"NRDS"+bytes([version])
            assert read("5Q") == (fingerprint, t, seed, n, rank)
            if version == 4:
                assert read("2Q") == (cursor, live)
            size, = read("Q")
            if counters is None:
                counters = [0]*size
            assert len(counters) == size
            for j, value in enumerate(read("q"*size)):
                counters[j] += value
            while f.peek(1):
                tag, length = read("QQ")
                sourced = length == 0
                if sourced:
                    length, = read("Q")
                assert tag == 0 and length in (1, 2)
                ids = []
                for _ in range(length):
                    i, kind, x, y, z, state = read("QQdddQ")
                    assert i not in seen and i < cursor
                    seen[i] = kind, state, (x, y, z), None
                    ids.append(i)
                if length == 2:
                    a, b = ids
                    assert a < b
                    seen[a], seen[b] = (*seen[a][:3], b), (*seen[b][:3], a)
                for _ in range(read("Q")[0]):
                    i = ids[0]
                    j, distance, weight, state = read("QddQ")
                    src = read("Q")[0] if sourced else 0
                    assert length == 1 and i < j and (i, j) not in histories and distance > 0 and weight > 0
                    histories[i, j] = distance, weight, state, src
    assert seen == frame
    return frame, cursor, histories, tuple(counters)


def bonds(frame):
    return {(i, v[-1]) for i, v in frame.items() if v[-1] is not None and i < v[-1]}


def ids(values):
    return set() if values == "-" else set(map(int, values.split(",")))


def observe(path, first, last, n, fingerprint, seed, mode):
    frames, poses = domain_coupled.frames(path, BIN/"nerdss-data", n, first, last, cache=False)
    counts = merged("counts", *(path/f"DATA/copy_numbers_time_{r}.dat" for r in range(n)))
    labels = merged("observables", *(path/f"DATA/observables_time_{r}.dat" for r in range(n)))
    data, obs = [list(csv.reader(rows))[1:] for rows in (counts, labels)]
    events = [table(path/f"events-{r}.tsv") for r in range(n)]
    assert all(len(v) == len(frames) for v in [data, obs, *events])
    history, results = {}, {}
    for j, (t, frame) in enumerate(frames.items()):
        assert sum(map(int, data[j][1:])) == len(frame) - len(bonds(frame))
        assert data[j][0] == obs[j][0] and abs(float(obs[j][0])-t*1e-7) < 1e-15
        rows = [part[j] for part in events]
        assert all(int(row["step"]) == t for row in rows)
        assert sum(int(r["dimers"]) for r in rows) == len(bonds(frame))
        cursor = len(frame)
        if mode == "birth":
            cursor = int(rows[0]["allocated"])
            assert all(int(r["allocated"]) == cursor for r in rows)
            if t != first:
                old = frames[t-1]
                born = set().union(*(ids(r["created_ids"]) for r in rows))
                lost = set().union(*(ids(r["removed_ids"]) for r in rows))
                assert born == frame.keys()-old.keys() == set(range(results[t-1][1], cursor))
                assert lost == old.keys()-frame.keys()
        results[t] = frame, cursor, data[j], obs[j]
        if (path/f"restart-{t}").exists():
            saved = read_save(path, t, n, fingerprint, seed, frame, mode)
            assert cursor == saved[1]
            history[t] = saved
    assert last in history
    return results, history, [poses, digest(counts), digest(labels)]


def emit(case, seed, k, runs, timeline, saved, mode):
    path = ROOT/f"{case}-{seed}-{k}"
    path.mkdir()
    for p in (ROOT/"input").glob("*.mol"):
        shutil.copyfile(p, path/p.name)
    shutil.copyfile(ROOT/"input"/(case+".inp"), path/"model.inp")
    shutil.copyfile(ROOT/"input"/(case+".txt"), path/"coords")
    output = invoke(path, "serial", ["-c", "coords", "-s", str(seed)], k)
    fingerprint, original = snapshot(output/"restart.rsdat", k, mode, case)
    serial = []
    for stem in ("copy_numbers", "observables"):
        with (output/(stem+"_time.dat")).open() as f:
            serial.append(list(csv.reader(f))[-1])
    cut = (10+k)//2
    start = ["--import-native", "serial/restart.rsdat", "-s", str(seed)]
    resume = ["-r", f"pause/restart-{cut}/manifest"]
    known = {k: original}
    hashes = {}
    direct = {}
    for tag, n, threads, first, last, args in [
            ("one", 1, 1, k, 10, start), ("origin", 4, 1, k, k, start),
            ("four", 4, 1, k, 10, start), ("hybrid", 2, 2, k, 10, start),
            ("pause", 4, 1, k, cut, start), ("tail", 2, 2, cut, 10, resume)]:
        dest = invoke(path, tag, args, last, n, threads, n == 4)
        results, checkpoints, digests = observe(dest, first, last, n, fingerprint, seed, mode)
        if tag == "one":
            direct = results
            assert results[k] == (*original[:2], *serial), (case, seed, k, results[k], serial)
        assert hashes.setdefault((first, last), digests) == digests
        for t, value in results.items():
            assert direct[t] == value, (case, seed, k, tag, t)
        for t, value in checkpoints.items():
            assert known.setdefault(t, value) == value, (case, seed, k, tag, t, known[t], value)
        runs.writerow([case, seed, k, tag, n, threads, first, last, len(results), len(checkpoints), *digests])
    for t, (frame, cursor, copies, labels) in direct.items():
        old = direct[max(t-1, k)][0]
        created, lost = len(frame.keys()-old.keys()), len(old.keys()-frame.keys())
        current, prior = bonds(frame), bonds(old)
        changes = sum(frame[i][1] != old[i][1] for i in frame.keys() & old.keys())
        high = sum(1 for kind, state, _, _ in frame.values() if state == 1 and kind == int(case == "mirror"))
        ids_here = ",".join(map(str, sorted(frame))) or "-"
        links = ",".join(f"{a}-{b}" for a, b in sorted(current)) or "-"
        timeline.writerow([case, seed, k, t, len(frame), cursor, created, lost, len(current),
                           len(current-prior), len(prior-current), changes, high,
                           ",".join(copies[1:]), ",".join(labels[1:]), ids_here, links])
    for t, (pts, cursor, history, values) in sorted(known.items()):
        sources = sum(src != 0 for _, _, _, src in history.values())
        text = ",".join(f"{a}-{b}:{d}:{w}:{s}:{o}" for (a,b), (d,w,s,o) in sorted(history.items()))
        saved.writerow([case, seed, k, t, len(pts), cursor, len(history), sources,
                        ",".join(map(str, values)) or "-", text or "-"])
    print(case, seed, k, len(original[0]), original[1], len(original[2]), original[3], len(known))


def main(mode):
    module, variants = VARIANTS[mode]
    module.prepare(ROOT, Path("rust/tests/fixtures/point_types"))
    with (ROOT/"runs.tsv").open("w") as a, (ROOT/"states.tsv").open("w") as b, (ROOT/"saved.tsv").open("w") as c:
        writers = [csv.writer(out, delimiter="\t", lineterminator="\n") for out in (a, b, c)]
        writers[0].writerow("case seed cut tag ranks threads start end frames manifests poses counts labels".split())
        writers[1].writerow("case seed cut step live cursor born lost bonds joined split switches high copies labels ids links".split())
        writers[2].writerow("case seed cut step live cursor histories sourced labels records".split())
        for case in variants:
            for seed in (1, 17, 123):
                for k in (1, 3, 6):
                    emit(case, seed, k, *writers, mode)
                    for out in (a, b, c):
                        out.flush()


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main(sys.argv[2])
