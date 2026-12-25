"""Cross over from serial bodies to region streams at an absolute step."""
import csv
import re
import subprocess

from domain_assemblies import cases, digest, exe, groups, metrics, model, root, run, table, validate

FIELDS = "domains changes counts histogram observables transitions complexes cif".split()
LAYOUTS = (("one", "1x1x1", 1), ("four", "2x2x1", 1), ("tail", "1x2x1", 2))
FORMATS = (("native", "--import-native", "restart.rsdat"), ("text", "--import-cpp", "restart.dat"))


def configure(folder):
    path = folder/"model.inp"
    text = re.sub(r"(?im)^\s*(restartWrite|transitionWrite|bondedComplexWrite)\s*=.*$", "", path.read_text())
    path.write_text(text.replace("start parameters", """start parameters
    bondedComplexWrite = 1
    restartWrite = 5
    transitionWrite = 1"""))


def prepare(folder, step, seed=123):
    path = folder/f"source-{step}"
    with (folder/f"source-{step}.log").open("w") as f:
        subprocess.run([exe/"nerdss-rs", "-f", "model.inp", "-s", str(seed), "-c", "coords",
                        "--export-cpp", "--until", str(step), "--out", path],
                       cwd=folder, stdout=f, stderr=f, timeout=60, check=True)
    return path


def origin_check(path, data, start, order=None):
    for field, name in [("counts", "copy_numbers"), ("observables", "observables")]:
        file = path/(name+"_time.dat")
        if field not in data:
            assert field == "observables" and (not file.exists() or not file.stat().st_size)
            continue
        with file.open() as f:
            reference = list(csv.reader(f))
        imported = list(csv.reader(data[field]))
        assert reference[0] == imported[0], (field, reference[0], imported[0])
        assert list(map(float, reference[-1])) == list(map(float, imported[1])), (field, reference[-1], imported[1])
    source = (path/"final_coords.xyz").read_text().splitlines()
    expected = [list(map(float, line.split()[1:])) for line in source[2:]]
    points = {}
    for line in data["domains"]:
        t, idx, kind, x, y, z, owner, sites = line.split("\t")
        if int(t) != start:
            break
        center = list(map(float, [x, y, z]))
        actual = points[int(idx)] = [center]
        for site in sites.split("|"):
            offset = [float(value) for value in site.split(",")[:3]]
            actual.append([a+b for a, b in zip(center, offset)])
    if order is None:
        order = list(points)
    assert set(order) == set(points)
    actual = [p for i in order for p in points[i]]
    assert int(source[0]) == len(expected) == len(actual)
    error = max((abs(x-y) for p, q in zip(actual, expected) for x, y in zip(p, q)), default=0.)
    assert error <= 5.01e-7, (path, error)
    return len(expected), error


def check_tail(full, data, offset):
    assert full.keys() == data.keys()
    assert data["domains"] == [r for r in full["domains"] if int(r.split("\t")[0]) >= 5]
    if "complexes" in data:
        assert data["complexes"] == [r for r in full["complexes"] if int(r.split("\t")[0]) > 5]
    assert data["changes"] == [r for r in full["changes"] if int(r.split(",")[0][4:]) > 5]
    for k in ("counts", "observables"):
        if k in data:
            assert data[k] == full[k][:1]+full[k][1+offset:]
    assert data["transitions"] == full["transitions"][offset:]
    assert data["cif"] == full["cif"]


def compare(folder, source, step, population, out, states, formats=FORMATS, kinds=None, observer=None):
    for mode, option, filename in formats:
        prefix = f"{mode}-{step}-"
        for part, grid, threads in LAYOUTS:
            tail = part == "tail"
            start = 5 if tail else step
            parent = prefix+"four" if tail else None
            origin = None if tail else (option, source/filename)
            dest, ranks = run(folder, start, 10, prefix+part, grid, threads, parent,
                              seed=5489, hierarchical=part == "four", origin=origin)
            totals = metrics(dest, ranks, start, 10, population)
            data = validate(dest, ranks, start, 10, kinds)
            data["complexes"] = [f"{t}\t{entry}" for t in range(start+1, 11)
                                 for entry in groups(dest, ranks, t)]
            key = [folder.name, step, mode, part]
            if observer:
                observer(key, start, data)
            if tail:
                check_tail(full, data, start-step)
                points, err = 0, 0.
            else:
                points, err = origin_check(source, data, start)
                if part == "one":
                    full = data
                else:
                    assert full == data, (key, [k for k in full if full[k] != data.get(k)])
            events = [table(dest/f"events-{r}.tsv") for r in range(ranks)]
            for i, t in enumerate(range(start, 11)):
                row = [sum(int(log[i][k]) for log in events)
                       for k in ("particles", "bonds", "associations", "releases", "migrated")]
                assert i or not any(row[2:])
                states.writerow([*key, t, *row])
            out.writerow([*key, grid, threads, start, 10, points, f"{err:.12g}", *totals,
                           *(digest(data[k]) if k in data else "-" for k in FIELDS)])


def campaign(inputs, observer=None):
    with (root/"rigid_origins.tsv").open("w") as f, (root/"origin_steps.tsv").open("w") as g:
        out, states = [csv.writer(x, delimiter="\t", lineterminator="\n") for x in (f, g)]
        out.writerow(("case cut mode part grid threads start end positions error regions associations "
                      "cross releases migrated migrated_linked replays rounds bytes max_bonds").split()+FIELDS)
        states.writerow("case cut mode part step particles bonds formed broken migrated".split())
        for args in inputs:
            compare(*args[:4], out, states, *args[4:], observer=observer)
            f.flush()
            g.flush()


def rigid():
    for name in cases:
        folder, last = model(name)
        assert last >= 10
        configure(folder)
        pop = len((folder/"coords").read_text().splitlines())
        for step in (1, 4):
            yield folder, prepare(folder, step), step, pop


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    campaign(rigid())
