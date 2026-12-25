"""Check explicit membrane anchoring, edits and repartition on real MPI ranks."""
import csv
import re

from domain_assemblies import root, run, validate, metrics, groups, digest
from explicit_rates import prepare, stop
from plane_multi import contacts, targets

LAYOUTS = (
    ("one", "1x1x1", 1, 0, 1, None, ""),
    ("four", "2x2x1", 1, 0, 1, None, ""),
    ("middle", "1x1x2", 2, 1, 1, "four", "middle"),
    ("held", "1x1x1", 1, 1, 3, "one", "middle"),
    ("held_many", "2x1x2", 1, 1, 3, "middle", "middle"),
    ("go", "1x3x1", 1, 1, 1, "middle", "middle+active"),
    ("full", "1x1x1", 1, 1, 10, "one", "middle+active"),
    ("advanced", "2x1x2", 1, 1, 10, "go", "middle+active"),
    ("tail", "1x3x1", 1, 5, 10, "advanced", "middle+active"),
)
EQUAL = dict(four="one", held_many="held", advanced="full")
FIELDS = "domains changes counts histogram observables transitions complexes cif".split()


def cases():
    if targets:
        for first in ("syn", "alt"):
            for case in ("dual", "contest", "adapter"):
                for label in ("distinct", "shared", "bond", "silent"):
                    yield 44, case, first, label
        return
    for version, names in [(9, "fast-mem fast-memcycle"),
                           (16, "small_plane_held small_chain_cycle small_survive"),
                           (19, "switch plane survive")]:
        for name in names.split():
            yield version, name, "-", "-"
    for first in ("syn", "alt"):
        for case in ("dual", "contest", "adapter"):
            for label in ("distinct", "bond"):
                yield 44, case, first, label


def setup(version, case, first, label):
    name = case if version < 44 else "-".join((first, case, label))
    folder = root / name
    if version == 44:
        contacts(folder, first, case, label, "123")
    else:
        prepare(folder, version, case)
    return configure(folder, version, ("middle", "active"))


def configure(folder, version, edits):
    path = folder / "model.inp"
    text = re.sub(r"(?im)^\s*(pdbWrite|transitionWrite|bondedComplexWrite|assocDissocWrite|restartWrite)\s*=.*$",
                  "", path.read_text())
    path.write_text(text.replace("start parameters", """start parameters
    assocDissocWrite = true
    bondedComplexWrite = 1
    pdbWrite = 1
    restartWrite = 5
    transitionWrite = 1"""))
    # Keep edit names distinct from the output directories.
    for edit in edits:
        (folder / edit).rename(folder / (edit + ".inp"))
    centers = (folder / "coords").read_text().splitlines()
    floor = float(centers[2 if version == 9 else 0][46:54])
    return folder, len(centers), floor


def at_or_after(rows, step):
    return [r for r in rows if int(r.split("\t", 1)[0]) >= step]


def inspect(result, version, case, label, floor, start, end):
    frames = {step: {} for step in range(start, end+1)}
    for line in result["domains"]:
        t, i, k, _, _, z, _, sites = line.split("\t")
        site_rows = [site.split(",") for site in sites.split("|")]
        frames[int(t)][int(i)] = (int(k), float(z), site_rows)
    state = []
    for t, particles in frames.items():
        plane = [p for p in particles.values() if p[0] == (2 if version == 9 else 0)]
        assert len(plane) == (2 if case == "dual" else 1)
        assert all(abs(p[1]-floor) <= 1e-8 for p in plane)
        actual = [int(sites[0][3]) for _, _, sites in plane]
        p, q = actual.count(1), actual.count(2)
        assert all(s in (0, 1, 2) if targets else s in (0, 1) for s in actual)
        converted = p + q
        bound = sum(sites[0][4] != "-" for _, _, sites in plane)
        links = sum(site[4] != "-" for _, _, sites in particles.values() for site in sites) // 2
        adapter = sum(sites[0][4] != "-" for k, _, sites in particles.values() if k >= 3)
        assert converted + bound <= len(plane)
        if state:
            assert converted >= state[-1][1]
            if targets:
                assert p >= state[-1][5] and q >= state[-1][6]
        state.append((t, converted, bound, links, adapter) + ((p, q) if targets else ()))
    if version >= 19:
        rows = list(csv.DictReader(result["observables"]))
        counts = list(csv.DictReader(result["counts"]))
        expected = [rec for rec in state if rec[0] > 0]
        assert len(rows) == len(expected) and len(counts) >= len(expected)
        for frame, row, copies in zip(expected, rows, counts[-len(expected):]):
            _, converted, bound, _, adapter = frame[:5]
            total = int(row["pip2P"]) + sum(int(row.get(k, 0)) for k in ("otherP", "altP", "thirdP"))
            if label == "silent":
                assert 0 <= total <= converted
            else:
                assert total == converted + (adapter if label == "bond" else 0)
            if targets:
                p, q = frame[5:]
                assert int(copies["pip2(head~P)"]) == p
                assert int(copies["pip2(head~Q)"]) == q
                assert ("otherP" in row) == (label == "distinct")
                if label in ("distinct", "silent"):
                    assert int(row["pip2P"]) == p
            else:
                assert int(copies["pip2(head~P)"]) == converted
            assert int(copies["pip2(head~U)"]) + converted + bound == len(plane)
    return state


def compare(params, out, steps, prepare_case=setup, inspect_case=inspect, layouts=LAYOUTS, equal=EQUAL):
    version, case, first, label = params
    folder, pop, floor = prepare_case(*params)
    saved = {}
    for part, shape, threads, start, end, parent, edits in layouts:
        dest, ranks = run(folder, start, end, part, shape, threads, parent,
                          edits.split("+") if edits else (), hierarchical=part == "advanced")
        totals = metrics(dest, ranks, start, end, pop)
        data = validate(dest, ranks, start, end)
        data["complexes"] = [f"{t}\t{entry}" for t in range(start+1, end+1)
                             for entry in groups(dest, ranks, t)]
        history = inspect_case(data, version, case, label, floor, start, end)
        if parent:
            assert [r for r in data["domains"] if int(r.split("\t")[0]) == start] == [
                r for r in saved[parent]["domains"] if int(r.split("\t")[0]) == start]
            if start == end:
                assert not data["changes"] and totals[:7] == [0]*7
        if part in equal:
            reference = saved[equal[part]]
            assert data.keys() == reference.keys()
            for k in data:
                assert data[k] == reference[k], (params, part, k)
        if part == "tail":
            full = saved["full"]
            origin = int(full["domains"][0].split("\t", 1)[0])
            assert origin <= start <= end and int(full["domains"][-1].split("\t", 1)[0]) == end
            assert data["domains"] == at_or_after(full["domains"], start)
            assert data["complexes"] == at_or_after(full["complexes"], start+1)
            assert data["changes"] == [r for r in full["changes"] if int(r.split(",")[0][4:]) > start]
            for k in ("counts", "observables"):
                if k in data:
                    # Counts include step zero. Observations begin at the
                    # first positive step or at the actual restart origin.
                    initial = int(k == "observables")
                    first, resumed = max(origin, initial), max(start, initial)
                    assert len(full[k]) == end-first+2 and len(data[k]) == end-resumed+2
                    assert data[k][0] == full[k][0] and data[k][1:] == full[k][1+resumed-first:]
            assert len(full["transitions"]) == end-origin+1
            assert data["cif"] == full["cif"] and data["transitions"] == full["transitions"][start-origin:]
        saved[part] = data
        key = [stop, *params, part]
        steps.writerows([*key, *frame] for frame in history)
        out.writerow([*key, shape, threads, start, end, edits or "-", *totals,
                      *(digest(data[k]) if k in data else "-" for k in FIELDS)])
    return saved


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    with (root / "domain_plane.tsv").open("w") as f, (root / "plane_events.tsv").open("w") as g:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        steps = csv.writer(g, delimiter="\t", lineterminator="\n")
        keys = "rate version case first label part ".split()
        out.writerow(keys + ("grid threads start end edits regions associations cross releases migrated "
                             "migrated_linked replays rounds bytes max_bonds").split() + FIELDS)
        steps.writerow(keys + "step converted anchored bonds adapter".split() + (["P", "Q"] if targets else []))
        for item in cases():
            compare(item, out, steps)
            f.flush()
            g.flush()
