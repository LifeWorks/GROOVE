"""Resolve changed release rates through rank and worker changes."""
import csv
import sys

from rank_regions import ROOT, digest, invoke, merged, table
from point_release_reference import cases
from point_release_rates import changes, make


def observe(path, ranks, start, end, shared, scene, reference):
    def series(command, name):
        return merged(command, *(path/f"DATA/{name}_time_{r}.dat" for r in range(ranks)))
    poses = merged("domains", "--ranks", ranks, path)
    log = merged("changes", "--ranks", ranks, path)
    copies = series("counts", "copy_numbers")
    labels = series("observables", "observables")
    events = [row for i in range(ranks) for row in table(path/f"events-{i}.tsv")]
    sums = [sum(int(row[k]) for row in events) for k in ("associations", "releases", "cross")]
    assert len(log) == sums[0]+sums[1]
    times = range(start, end+1)
    assert len(copies) == len(labels) == len(times)+1
    frames = {t: {} for t in times}
    for row in csv.DictReader(poses, delimiter="\t"):
        t, i = int(row["step"]), int(row["id"])
        assert 0 <= i <= 2 and i not in frames[t] and int(row["kind"]) == i
        frames[t][i] = row
    for t, counts, obs in zip(times, csv.DictReader(copies), csv.DictReader(labels)):
        points = frames[t]
        assert len(points) == 3
        bound = int(points[1]["partner"] == "0")
        assert [points[i]["partner"] for i in range(3)] == (["1", "0", "-"] if bound else ["-"]*3)
        p = int(points[1]["state"])
        assert p in (0, 1) and p+bound <= 1
        expected = {"A(s)":1-bound, "B(s~U)":1-p-bound, "B(s~P)":p, "C(s)":1,
                    "A(s!1).B(s~U!1)":bound}
        assert {k.strip():int(v) for k,v in list(counts.items())[1:]} == expected
        if scene == "bind":
            assert (p, bound) == (int(t >= 4), int(t < 4)), (path, t, p, bound)
        labels_row = {k.strip():int(v) for k,v in list(obs.items())[1:]}
        if shared:
            data, prior, edits, hits = reference[t]
            assert points == data and counts == prior
            assert labels_row == {"all": bound+edits+hits}, (path, t, labels_row, edits, hits)
        else:
            assert labels_row["bound"] == bound
            edits, hits = labels_row["edits"], labels_row["hits"]
            assert p == int(scene == "switch")+edits-hits, (path, t, p, edits, hits)
            value = points, counts, edits, hits
            assert reference.setdefault(t, value) == value, (path, t)
    return [*sums, *(digest(v) for v in (poses, copies, labels, log))]


def trial(case, direction, order, scene, seed, shared, reference, writer):
    folder = ROOT/(case+("-shared" if shared else "-separate"))
    text = make(folder, direction, order, scene, shared, held=scene == "bind")
    text = text.replace("start parameters", "start parameters\n    assocDissocWrite = true")
    (folder/"model.inp").write_text(text)
    invoke(folder, "parent", ["-s", str(seed), "-c", "initial.txt", "--export-cpp"], 1)
    native = ["--import-native", "parent/restart.rsdat", "-s", str(seed)]
    cpp = ["--import-cpp", "parent/restart.dat", "-s", str(seed)]

    def resume(name, step):
        return ["-r", f"{name}/restart-{step}/manifest"]

    for tag, source, n, start, end, ranks, workers, balance in [
            ("now", native, 1, 1, 1, 2, 2, False),
            ("one", cpp, 1, 1, 3, 1, 1, False),
            ("two", native, 1, 1, 3, 2, 2, True),
            ("four", resume("now", 1), 1, 1, 3, 4, 1, True),
            ("first", resume("one", 3), 2, 3, 6, 4, 1, True),
            ("second", resume("two", 3), 2, 3, 6, 1, 1, False),
            ("third", resume("four", 3), 2, 3, 6, 2, 2, True),
            ("tail", resume("first", 6), 3, 6, 10, 2, 2, False),
            ("more", resume("second", 6), 3, 6, 10, 4, 1, True),
            ("final", resume("third", 6), 3, 6, 10, 1, 1, False),
            ("end", resume("tail", 10), 3, 10, 10, 1, 1, False)]:
        dest = invoke(folder, tag, source+changes(n), end, ranks, workers, balance)
        data = observe(dest, ranks, start, end, shared, scene, reference)
        writer.writerow([case, int(shared), tag, n, start, end, ranks, workers, *data])
        print(case, shared, tag, *data[:3])


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    direction = sys.argv[2]
    with (ROOT/"segments.tsv").open("w") as out:
        writer = csv.writer(out, delimiter="\t", lineterminator="\n")
        writer.writerow("case shared segment prefix first end ranks workers formed released cross poses copies labels changes".split())
        for case, order, scene, seed in cases(direction):
            if order in ("bcf", "fcb") and (scene != "bind" or seed == 123):
                reference = {}
                for shared in (False, True):
                    trial(case, direction, order, scene, seed, shared, reference, writer)
                    out.flush()
    assert len(table(ROOT/"segments.tsv")) == 220
