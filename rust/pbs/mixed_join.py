"""Compare complete frame and event sequences for soluble bodies near a wall."""
from itertools import product
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED
import csv
import math
import shutil

from mixed_bodies import invoke, validate, counts
from mixed_body_inputs import prepare
from site_switch import cpp, root, rust

original = (1, 17, 123, 832)
extra = (*range(2, 17), 18)


def samples(rows):
    if len(rows) == 12:
        assert rows[-1] == rows[-2]
        rows.pop()
    assert len(rows) == 11
    return rows


def xyz(path):
    it = iter(path.read_text().splitlines())
    poses = []
    for n in it:
        assert next(it).strip() == f"iteration: {min(len(poses),10)}"
        poses.append([next(it) for _ in range(int(n))])
    return samples(poses)


def observations(folder, streams):
    with (folder/"copy_numbers_time.dat").open() as f:
        header, *rows = csv.reader(f)
    numbers = samples([tuple(map(int, row[1:])) for row in rows])
    with (folder/"bound_pair_time.dat").open() as f:
        names, *rows = f.read().splitlines()
    pairs = samples([tuple(map(int, row.split()[1:])) for row in rows])
    events = [[] for _ in range(11)]
    with (folder/"assoc_dissoc_time.dat").open() as f:
        for row in csv.reader(f):
            events[int(row[0].split(":")[1])].append(row[1:])
    rng = [b""] + [(streams/f"rng_state{t}").read_bytes()[:4996] for t in range(1, 11)]
    assert all(len(r) == 4996 for r in rng[1:])
    return (header, names.split()[1:]), [xyz(folder/"trajectory.xyz"), numbers, pairs, events, rng]


def geometry(mix, sphere, data):
    poses, counts, pairs, changes, _ = data
    edges = set()
    joined = released = bonded = 0
    for frame, row, counters, events in zip(poses, counts, pairs, changes):
        positions = {}
        i = cursor = 0
        while cursor < len(frame):
            kind, width = mix.member(i)
            for k in range(width+1):
                name, *values = frame[cursor+k].split()
                assert name == "ABC"[kind]
                point = tuple(map(float, values))
                assert len(point) == 3
                if sphere:
                    assert math.hypot(*point) <= 25.000001
                else:
                    assert max(map(abs, point)) <= 21.000001
                positions[i,k-1] = point
            cursor += width + 1
            i += 1
        for action, left, a, x, right, b, y in events:
            a, x, b, y = map(int, (a,x,b,y))
            assert mix.bond(a,x,b,y)
            assert left == "ABC"[mix.member(a)[0]] and right == "ABC"[mix.member(b)[0]]
            key = (a,x,b,y)
            if action == "BOND":
                assert key not in edges
                edges.add(key)
                joined += 1
            else:
                assert action == "BREAK"
                edges.remove(key)
                released += 1
        assert sum(row[-2:]) == len(edges) == sum(counters[:2])
        assert counters[-1] == joined
        for a,x,b,y in edges:
            assert abs(math.dist(positions[a,x],positions[b,y])-1) <= 2e-6
            bonded += 1
    return joined, released, bonded


def compare(d, seed, exe, ordered=True):
    args = ["-f", "model.inp", "-s", str(seed), "-c", "coords"]
    options = ["--serial-neighbors"] if ordered else []
    invoke(d, "rust", [rust, *args, *options, "--out", "rs"])
    invoke(d, "cpp", [exe, *args])
    head, test = observations(d/"rs", d/"rs/RESTARTS")
    reference, control = observations(d/"DATA", d/"RESTARTS")
    assert head == reference
    differences = [next((t for t, (x,y) in enumerate(zip(a,b)) if x != y), "-")
                   for a,b in zip(test, control)]
    return test, control, differences


def save(archive, d):
    for name in ("model.inp", "coords", "A.mol", "B.mol", "C.mol", "clat.mol"):
        if (d/name).exists():
            archive.write(d/name, d.name+"/"+name)
    for folder in ("rs", "DATA"):
        for name in ("trajectory.xyz", "assoc_dissoc_time.dat", "bound_pair_time.dat", "copy_numbers_time.dat"):
            path = d/folder/name
            archive.write(path, str(path.relative_to(root)))
    for folder in ("rs/RESTARTS","RESTARTS"):
        for t in range(1,11):
            path = d/folder/f"rng_state{t}"
            archive.write(path, str(path.relative_to(root)))


def seven(archive, ordered):
    d = root/("seven_serial" if ordered else "seven_default")
    d.mkdir()
    shutil.copy("sample_inputs/VALIDATE_SUITE/clathrin/clat.mol", d/"clat.mol")
    text = Path("rust/tests/fixtures/sphere_assembly/seven.inp").read_text()
    text = text.replace("start parameters","start parameters\n    RNGwrite = 1\n    assocDissocWrite = true")
    (d/"model.inp").write_text(text.replace("restartWrite = 10","restartWrite = 1"))
    (d/"coords").write_text("ATOM      1 COM  clat    1      90.000   0.000  -6.500\n"
                            "ATOM      2 COM  clat    2      81.195 -15.710   0.821\n")
    test, control, diff = compare(d, 123, root/"sphere", ordered)
    if not ordered:
        assert test[2][1][-1] == 0 and test[2][1][-5] == 2
    print(d.name, test[2][1], control[2][1], diff)
    save(archive, d)
    return [d.name, *test[2][1], *control[2][1], *diff]


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    fields = "xyz counts pairs changes rng".split()
    with ZipFile(root/"joins.zip", "w", ZIP_DEFLATED) as archive, (root/"joins.tsv").open("w") as result:
        out = csv.writer(result, delimiter="\t", lineterminator="\n")
        out.writerow(["volume", "target", "seed", "set", "live", "joined", "released", "bonded",
                      "system", "span", *fields])
        for sphere, target, seed in product((True, False), range(3), original+extra):
            volume = "sphere" if sphere else "box"
            name = f"{volume}_{target}_{seed}"
            print(name)
            d, mix, _, _ = prepare(root/name, target, "birth", sphere, True)
            test, control, diff = compare(d, seed, root/"sphere" if sphere else cpp)
            live = validate(d/"rs", mix, "birth", counts(d/"rs")[1])[0]
            events = geometry(mix, sphere, test)
            out.writerow([volume, target, seed, "original" if seed in original else "new",
                          live, *events, *test[2][-1][4:6], *diff])
            result.flush()
            if sphere and seed == 17 and target < 2:
                save(archive, d)
        with (root/"seven.tsv").open("w") as f:
            out = csv.writer(f, delimiter="\t", lineterminator="\n")
            counters = "bound loops partner system span planar bulk mixed joined".split()
            out.writerow(["run", *("rs_"+s for s in counters), *("cpp_"+s for s in counters), *fields])
            for ordered in (False, True):
                out.writerow(seven(archive, ordered))
