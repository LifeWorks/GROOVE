"""Compare original free encounters and dimers across new regional starts."""
import csv
from pathlib import Path
import shutil
import struct

from rank_regions import ROOT, invoke, digest, merged, table

FIX = Path("rust/tests/fixtures")
SURFACE = Path("sample_inputs/VALIDATE_SUITE/bimolecular_reversible")


def cases():
    for key in ("history-3", "dual-1", "partial-3", "partial-5", "self-3",
                "compete-1", "spectator-3", "reverse-2"):
        yield key, FIX/"network"/(key[:-2]+".inp"), FIX/"network", FIX/"serial_pairs"/key
    for name in ("random", "ordinary", "bound", "cycle", "edge", "many"):
        yield "sphere-"+name+"-3", FIX/"sphere_pair"/(name+".inp"), FIX/"pair", FIX/"serial_sphere_pairs"/(name+"-3")
    for name, geometry in (("plane", "2D"), ("mixed", "3Dto2D")):
        for step in (1, 2):
            key = f"{name}-{step}"
            yield key, FIX/name/"cycle.inp", SURFACE/("rev_"+geometry), FIX/"serial_plane_pairs"/key
    label = FIX/"labeled_pair"
    yield "labeled-1", label/"short.inp", label, label/"bound"


def baseline(path, k):
    lines = path.read_text().splitlines()
    assert lines[0].split()[:2] == ["NERDSS-RS", "4"]
    fingerprint, step, live, _, next_id, links, _, _ = map(int, lines[1].split())
    assert step == k and live == next_id
    rows = iter(lines[3:])
    points, pairs, histories = {}, set(), {}
    for _ in range(live):
        who, kind, x, y, z, dx, dy, dz, state = next(rows).split()
        assert float(dx) == float(dy) == float(dz) == 0
        points[int(who)] = int(kind), float(x), float(y), float(z), int(state)
    for _ in range(links):
        a, left, b, right = map(int, next(rows).split())
        assert a < b and left == right == 0
        pairs.add((a, b))
    count = int(next(rows))
    for _ in range(count):
        a, b, distance, weight = next(rows).split()
        histories[int(a), int(b)] = float(distance), float(weight), points[int(b)][-1]
    assert (len(points), len(pairs), len(histories)) == (live, links, count)
    return fingerprint, (points, pairs, histories)


def shard(folder, ranks, t, seed, fingerprint):
    path = folder/f"restart-{t}"
    version, *spec = (path/"manifest").read_text().splitlines()[0].split()
    assert version in ("NRDM1", "NRDM2")
    assert list(map(int, spec)) == [fingerprint, t, seed, ranks]
    stateful = version == "NRDM2"
    points, pairs, histories = {}, set(), {}
    for r in range(ranks):
        with (path/f"rank-{r}.bin").open("rb") as f:
            def take(fmt):
                layout = struct.Struct("<"+fmt)
                return layout.unpack(f.read(layout.size))

            assert f.read(5) == b"NRDS"+bytes([int(version[-1])])
            assert take("5Q") == (fingerprint, t, seed, ranks, r)
            if stateful:
                assert take("Q") == (0,)
            while f.peek(1):
                if stateful:
                    assert take("Q") == (0,)
                size, = take("Q")
                assert size in (1, 2)
                group = []
                for _ in range(size):
                    who, kind, x, y, z = take("QQddd")
                    group.append(who)
                    assert who not in points
                    points[who] = kind, x, y, z, take("Q")[0] if stateful else 0
                count, = take("Q")
                if size == 2:
                    assert group[0] < group[1] and count == 0
                    pairs.add(tuple(group))
                for _ in range(count):
                    b, d, w = take("Qdd")
                    key = group[0], b
                    assert group[0] < b and key not in histories and d > 0 and w > 0
                    histories[key] = d, w, take("Q")[0] if stateful else 0
    return points, pairs, histories


def observe(path, n, start, end, seed, fingerprint):
    times = range(start, end+1)
    owners, frames = {t: {} for t in times}, {t: {} for t in times}
    events = []
    for r in range(n):
        for row in table(path/f"particles-{r}.tsv"):
            t, who = int(row["step"]), int(row["id"])
            assert who not in owners[t]
            owners[t][who] = r
        rows = table(path/f"events-{r}.tsv")
        assert [int(row["step"]) for row in rows] == list(times)
        events.append(rows)
    poses = merged("domains", "--ranks", n, path)
    counts = merged("counts", *(path/f"DATA/copy_numbers_time_{r}.dat" for r in range(n)))
    hist = merged("histogram", *(path/f"DATA/histogram_complexes_time_{r}.dat" for r in range(n)))
    data = list(csv.reader(counts))[1:]
    assert len(data) == len(times)
    for row in csv.DictReader(poses, delimiter="\t"):
        t, who = int(row["step"]), int(row["id"])
        pt = (int(row["kind"]), float(row["x"]), float(row["y"]), float(row["z"]), int(row.get("state", 0)))
        frames[t][who] = pt, row["partner"]
    states, saved = {}, {}
    moves = 0
    for j, t in enumerate(times):
        pts = {i: v[0] for i, v in frames[t].items()}
        pairs = {(i, int(b)) for i, (_, b) in frames[t].items() if b != "-" and i < int(b)}
        assert pts.keys() == owners[t].keys()
        assert all(owners[t][a] == owners[t][b] for a, b in pairs)
        live, bonds, made, lost = (sum(int(e[j][field]) for e in events)
                                  for field in ("particles", "dimers", "associations", "releases"))
        assert (live, bonds) == (len(pts), len(pairs))
        assert sum(map(int, data[j][1:])) == live - bonds
        if t == start:
            assert made == lost == 0
        else:
            old = states[t-1][1]
            assert made == len(pairs-old) and lost == len(old-pairs)
            assert pts.keys() == owners[t-1].keys()
            moves += sum(owners[t][i] != owners[t-1][i] for i in pts)
        states[t] = pts, pairs, data[j]
        if (path/f"restart-{t}").exists():
            groups = shard(path, n, t, seed, fingerprint)
            assert groups[:2] == (pts, pairs)
            saved[t] = groups
    assert end in saved
    return states, saved, moves, [digest(lines) for lines in (poses, counts, hist)]


def measure(name, folder, k, serial, seed, writer, history):
    fingerprint, original = serial
    cut = (k+10)//2
    stock = ["--import-cpp", "source.dat", "-s", str(seed)]
    native = ["--import-native", "serial/restart.rsdat", "-s", str(seed)]
    resume = ["-r", f"{seed}-pause/restart-{cut}/manifest"]
    known = {k: original}
    full, hashes = {}, {}
    for tag, n, workers, first, last, args in (
            ("one", 1, 1, k, 10, stock), ("hybrid", 2, 2, k, 10, stock),
            ("native", 4, 1, k, 10, native), ("origin", 4, 1, k, k, stock),
            ("pause", 4, 1, k, cut, stock), ("same", 4, 1, cut, 10, resume),
            ("fewer", 2, 2, cut, 10, resume)):
        dest = invoke(folder, f"{seed}-{tag}", args, last, n, workers, n == 4)
        frames, saved, moves, digests = observe(dest, n, first, last, seed, fingerprint)
        if tag == "one":
            full = frames
            assert full[k][:2] == original[:2]
        assert hashes.setdefault((first, last), digests) == digests
        for t, state in frames.items():
            assert full[t] == state, (name, seed, tag, t)
        for t, values in saved.items():
            assert known.setdefault(t, values) == values, (name, seed, tag, t, "history")
        writer.writerow([name, seed, tag, n, workers, first, last, len(frames), moves, len(saved),
                         len(saved[last][2]), *digests])
    for t, (points, pairs, counts) in full.items():
        old = full[max(k, t-1)][1]
        ids = ",".join(f"{a}-{b}" for a, b in sorted(pairs)) or "-"
        prior = known[t][2] if t in known else None
        contacts = "-" if prior is None else len(prior)
        if prior is not None:
            for (a, b), (d, w, state) in sorted(prior.items()):
                assert a in points and b in points
                assert points[b][-1] == state and not any(i in bond for bond in pairs for i in (a, b))
                history[1].writerow([name, seed, t, a, b, d, w, state])
        history[0].writerow([name, seed, t, len(points), len(pairs), len(pairs-old), len(old-pairs),
                             contacts, ids, ",".join(counts)])
    print(name, seed, k, len(original[0]), len(original[1]), len(original[2]), len(known))


def main():
    with (ROOT/"origins.tsv").open("w") as a, (ROOT/"bonds.tsv").open("w") as b, (ROOT/"contacts.tsv").open("w") as c:
        runs, frames, contacts = [csv.writer(out, delimiter="\t", lineterminator="\n") for out in (a, b, c)]
        runs.writerow("case seed part ranks threads start end frames migrations saves histories poses counts hist".split())
        frames.writerow("case seed step live pairs joined split histories links counts".split())
        contacts.writerow("case seed step left right distance weight state".split())
        for name, inp, mol, checkpoint in cases():
            folder = ROOT/name
            folder.mkdir()
            k = int(name[-1])
            for p in mol.glob("*.mol"):
                shutil.copyfile(p, folder/p.name)
            shutil.copyfile(inp, folder/"model.inp")
            for ext, target in ((".txt", "source.dat"), (".bin", "source.bin")):
                shutil.copyfile(checkpoint.with_suffix(ext), folder/target)
            ref = invoke(folder, "serial", ["--import-cpp", "source.dat", "--cpp-rng", "source.bin"], k)
            source = baseline(ref/"restart.rsdat", k)
            for seed in (19, 53):
                measure(name, folder, k, source, seed, runs, (frames, contacts))
                for stream in (a, b, c):
                    stream.flush()


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main()
