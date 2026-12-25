"""Append two membrane species to a soluble origin and classify new bonds."""
from collections import Counter
import csv
import os
from pathlib import Path
import shutil

from rank_regions import ROOT, digest, invoke, merged, table

fast = os.environ.get("FAST_RELEASE", "0") == "1"
stop = 20 if fast else 10
seeds = (1, 2, 3, 4, 7, 11, 19, 123)
classes = ("3d", "mixed", "2d")
files = ("restart.rsdat", "restart.dat", "rng_state")


def model(seed):
    src = Path("rust/tests/fixtures/gui")
    folder = ROOT/str(seed)
    folder.mkdir()
    for f in ("A.mol", "B.mol"):
        shutil.copy(src/f, folder)
    text = (src/"bind.inp").read_text().replace("A : 12", "A : 1").replace("B : 4", "B : 1")
    text = text.replace("100,100,100", "24,24,24").replace("restartWrite = 100", "restartWrite = 1")
    text = text.replace("start parameters", "start parameters\nassocDissocWrite = true")
    if fast:
        text = text.replace("nItr = 11", "nItr = 21")
    (folder/"model.inp").write_text(text)
    (folder/"coords").write_text("".join(f"ATOM  {i:5} COM    {k} {i:5}    {x:8.3f}{0.:8.3f}{-11.:8.3f}\n"
                                            for i, k, x in ((1, "A", -1), (2, "B", 1))))
    for kind in "CD":
        path = "state/B.mol" if kind == "C" else "B.mol"
        mol = (src/path).read_text().replace("Name = B", "Name = "+kind)
        mol = mol.replace("D = [10,10,10]", "isLipid=true\nD = [2,2,0]")
        mol = mol.replace("Dr = [0.1,0.1,0.1]", "Dr = [0,0,0]")
        (folder/(kind+".mol")).write_text(mol)
    mix = "A(s)+C(s~P)<->A(s!1).C(s~P!1)"
    plane = "C(s~P)+D(s)<->C(s~P!1).D(s!1)"
    for name, types, rules in (("c", "C : 4 (s~U)",
                                "C(s~U)->C(s~P)\nrate=1e10\nobserveLabel=changed\n"+mix),
                               ("d", "D : 4", plane)):
        (folder/f"{name}.inp").write_text(f"start molecules\n{types}\nend molecules\nstart reactions\n"
            f"{rules}\nonRate3Dka=988.19\noffRatekb=99.15\nsigma=2\nend reactions\n")
    for name, rule, on, off in (("off", "A(s)+B(s)<->A(s!1).B(s!1)", 988.19, "1e9"),
                                 ("slow", mix, 242.41, "1e9" if fast else "99.15"),
                                 ("fast", plane, 988.19, "1e9")):
        (folder/f"{name}.inp").write_text(f"start reactions\n{rule}\nonRate3Dka={on}\n"
                                          f"offRatekb={off}\nend reactions\n")
    return folder


def serial(folder, seed):
    def stage(label, args, last):
        return invoke(folder, label, [*args, "--export-cpp"], last)
    parent = stage("parent", ["-s", str(seed), "-c", "coords"], 1)
    current = parent
    for label, edits, last in (("now", first, 1), ("advance", first, 3),
                                ("two", both, 4), ("immediate", off, 4), ("final", all_edits, stop)):
        a = stage(label+"-native", ["-r", current/files[0], *edits], last)
        b = stage(label+"-text", ["--import-cpp", current/files[1], "--cpp-rng",
                                   current/files[2], *edits], last)
        for part in files:
            assert (a/part).read_bytes() == (b/part).read_bytes(), (folder, label, part)
        assert (a/files[0]).read_text().startswith("NERDSS-RS 52 ")
        if label == "immediate":
            together = stage("both-edits", ["-r", current/files[0], *all_edits], stop)
        if label == "final":
            for part in files:
                assert (a/part).read_bytes() == (together/part).read_bytes(), part
        current = a
    return digest((current/files[0]).read_text().splitlines())


def observe(path, n, start, end, count, activation=2):
    poses = merged("domains", "--ranks", n, path)
    events = merged("dimer-events", "--ranks", n, path)
    changes = merged("changes", "--ranks", n, path)
    counts = merged("counts", *(path/f"DATA/copy_numbers_time_{r}.dat" for r in range(n)))
    labels = merged("observables", *(path/f"DATA/observables_time_{r}.dat" for r in range(n)))
    pairs = {t: {} for t in range(start, end+1)}
    for row in csv.DictReader(poses, delimiter="\t"):
        step, i, kind = (int(row[k]) for k in ("step", "id", "kind"))
        assert i not in pairs[step] and i in range(count)
        assert kind == (i if i < 2 else 2 if i < 6 else 3)
        if i >= 2:
            assert float(row["z"]) == -12
        if kind == 2:
            assert int(row["state"]) == int(step >= activation)
        pairs[step][i] = row
    assert len(pairs) == len(events)-1 == len(counts)-1 == len(labels)-1
    previous = set()
    output = {}
    summary = Counter()
    for (t, points), e, values, (_, changed) in zip(
            pairs.items(), csv.DictReader(events, delimiter="\t"), csv.DictReader(counts),
            list(csv.reader(labels))[1:]):
        assert len(points) == count and int(e["step"]) == t
        assert int(changed) == 4*int(t >= activation), (path, t, changed)
        live = set()
        for i, p in points.items():
            if p["partner"] != "-" and int(p["partner"]) > i:
                j = int(p["partner"])
                k = {(0,1): 0, (0,2): 1, (2,3): 2}[int(p["kind"]), int(points[j]["kind"])]
                live.add((k, i, j))
        assert int(e["dimers"]) == len(live)
        for prefix, delta in (("formed_", live-previous), ("broken_", previous-live)):
            for k in range(3):
                actual = int(e[prefix+classes[k]])
                assert actual == (0 if t == start else sum(c == k for c, _, _ in delta))
                summary[prefix+classes[k]] += actual
        occupied = {i for _, a, b in live for i in (a, b)}
        expected = Counter()
        for i, p in points.items():
            kind = "ABCD"[int(p["kind"])]
            site = "s~"+("P" if t >= activation else "U") if kind == "C" else "s"
            if i not in occupied:
                expected[f"{kind}({site})"] += 1
        for k, _, _ in live:
            expected[("A(s!1).B(s!1)", "A(s!1).C(s~P!1)", "C(s~P!1).D(s!1)")[k]] += 1
        items = [(k.strip(), v) for k, v in list(values.items())[1:]]
        assert {k:int(v) for k, v in items if int(v)} == dict(expected), (path, values, expected)
        output[t] = points, e, values, changed
        previous = live
    assert len(changes) == sum(summary.values())
    return output, summary, [digest(x) for x in (poses, events, counts, labels, changes)]


first = ["-a", "c.inp"]
both = first + ["-a", "d.inp"]
off = both + ["-a", "off.inp"]
all_edits = off + ["-a", "slow.inp"] + (["-a", "fast.inp"] if fast else [])



def trial(seed, writer):
    folder = model(seed)
    snapshot = serial(folder, seed)
    native = ["--import-native", "parent/restart.rsdat", "-s", str(seed)]
    cpp = ["--import-cpp", "parent/restart.dat", "-s", str(seed)]

    def resume(name, at):
        return ["-r", f"{name}/restart-{at}/manifest"]

    reference = {}
    for label, origin, changes, start, end, n, workers, balance in (
            ("now", native, first, 1, 1, 2, 2, False),
            ("one", native, first, 1, 3, 1, 1, False),
            ("four", cpp, first, 1, 3, 4, 1, True),
            ("two", resume("now", 1), first, 1, 3, 2, 2, True),
            ("extra", resume("one", 3), both, 3, 4, 4, 1, True),
            ("more", resume("four", 3), both, 3, 4, 2, 2, False),
            ("all", resume("two", 3), both, 3, 4, 1, 1, False),
            ("new", resume("extra", 4), off, 4, 4, 1, 1, False),
            ("tail", resume("new", 4), all_edits, 4, stop, 2, 2, True),
            ("direct", resume("more", 4), all_edits, 4, stop, 1, 1, False),
            ("many", resume("all", 4), all_edits, 4, stop, 4, 1, True),
            ("end", resume("tail", stop), all_edits, stop, stop, 1, 1, False)):
        dest = invoke(folder, label, origin+changes, end, n, workers, balance)
        size = 6 if changes == first else 10
        results, totals, hashes = observe(dest, n, start, end, size)
        for t, row in results.items():
            old = reference.setdefault((size, t), row)
            assert row[0] == old[0] and row[2:] == old[2:], (folder, label, t)
            if t > start:
                assert row[1] == old[1], (folder, label, t)
            if size == 10 and t == 3:
                assert all(row[0][i] == p for i, p in reference[6, 3][0].items())
        writer.writerow([seed, label, start, end, size, n, workers, *(totals[k] for k in keys),
                         *hashes, snapshot])
        print(seed, label, sum(totals.values()))


keys = [prefix+k for prefix in ("formed_", "broken_") for k in classes]


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    with (ROOT/"segments.tsv").open("w") as out:
        writer = csv.writer(out, delimiter="\t", lineterminator="\n")
        writer.writerow(["seed", "segment", "first", "end", "particles", "ranks", "threads",
                         *keys, "poses", "events", "counts", "labels", "changes", "serial"])
        for seed in seeds:
            trial(seed, writer)
            out.flush()
    rows = table(ROOT/"segments.tsv")
    assert len(rows) == 12*len(seeds)
    if fast:
        for key in keys:
            assert sum(int(row[key]) for row in rows) > 0, key
