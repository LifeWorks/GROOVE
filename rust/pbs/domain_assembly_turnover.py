"""Independent edit decisions, physical output and NRAM4 records across MPI layouts."""
from collections import Counter
import csv
from hashlib import sha256
import math
import os
import struct

from domain_states import stream
from domain_assemblies import (root, fixtures, templates, run, validate, digest, table,
                               canonical_cif, merge)

modes = {"empty": 3, "birth": 4, "replace": 5, "state": 6, "shared": 7}
layouts = (
    ("one", "1x1x1", 1, 0, 10, None, False),
    ("four", "2x2x1", 1, 0, 10, None, False),
    ("split", "2x1x2", 1, 0, 3, None, True),
    ("still", "1x2x1", 2, 3, 3, "split", False),
    ("thirds", "1x1x3", 1, 3, 7, "still", True),
    ("rest", "2x1x1", 2, 7, 10, "thirds", False),
)
outputs = ("domains", "changes", "counts", "histogram", "observables", "cif", "transitions")
extras = ["x 0.15 0.1 0.05", "y -0.1 0.2 -0.2", "z 0.3 0.3 0.3",
          "w 0.05 0.2 0.15", "v -0.4 -0.1 0.2"]
stateful = {"state", "shared"}


def setup(mode, sphere, *, width=None, case=None, release=None):
    width = width or modes[mode]
    folder = root/((case or mode)+("_sphere" if sphere else "_box"))
    folder.mkdir()
    source = fixtures/"sites/homoTrimer-cycle.inp"
    model = source.read_text()
    model = model.replace("start parameters", "start parameters\n    assocDissocWrite = true")
    for key, old, new in (("restartWrite", 10, 1), ("pdbWrite", 1000000, 1),
                          ("transitionWrite", 10, 1), ("trajWrite", 1, 2)):
        model = model.replace(f"{key} = {old}", f"{key} = {new}")
    if sphere:
        model = model.replace("WaterBox = [321.47, 321.47, 321.47]", "isSphere = true\n    sphereR = 15")
    else:
        model = model.replace("321.47", "24")
    volume = 4*math.pi*15**3/3 if sphere else 24**3
    rate = 2.5/(0.6022*volume*3e-7)
    names = "cqxyzwv"[:width]
    mol = (templates/"homoTrimer/A.mol").read_text()+"\n"+"\n".join(extras[:width-2])+"\n"
    rule = "A(c) + A(q) <-> A(c!1).A(q!1)"
    pattern = ",".join(names)
    labels = {}
    extra = []

    def label(name):
        labels[name] = "net" if mode == "shared" else name
        return "\n    observeLabel = "+labels[name]

    model = model.replace("loopCoopFactor = 1", "loopCoopFactor = 1"+label("bound"))
    if mode in stateful:
        mol += "".join(f"state = {x}~U~P\n" for x in names)
        initial = ",".join(x+"~U" for x in names)
        model = model.replace("A : 2", f"A : 2({initial})")
        model = model.replace(rule, "A(c~U) + A(q~U) <-> A(c~U!1).A(q~U!1)")
        if release is None:
            site = names[-1]
            pattern = initial[:-1]+"P"
            options = "rate = 2e6"
        else:
            site, off, cat, free = release
            pattern = initial.replace(site+"~U", site+"~P")
            model = model.replace("offRatekb = 1000000000.0",
                                  f"offRatekb = {off}\n    kcat = {cat}\n    coupledRxnLabel = turn")
            options = f"rate = {free}\n    rxnLabel = turn"
        extra.append(f"A({site}~U) -> A({site}~P)\n    {options}"+label("changed"))
    if mode != "empty":
        source_state = pattern if release is None else initial
        extra.append(f"0 -> A({source_state})\n    rate = {rate}"+label("added"))
    if mode != "birth":
        loss = 1.5e6 if mode in stateful else 1e12
        extra.append(f"A({pattern}) -> 0\n    rate = {loss}"+label("lost"))
    (folder/"model.inp").write_text(model.replace("end reactions", "\n".join(extra)+"\nend reactions"))
    (folder/"A.mol").write_text(mol)
    (folder/"coords").write_text(source.with_suffix(".txt").read_text())
    return folder, labels


def births(t, mean=2.5, order=0):
    u = next(stream(123, t, order, 0x6269727468))
    k = 0
    p = cdf = math.exp(-mean)
    while u > cdf:
        k += 1
        p *= mean/k
        cdf += p
        assert k < 100
    return k


def inspect(dest, t, n, width, labels, allocated, live, links, prior=None, active=-1, mixture=None):
    directory = dest/f"restart-{t}"
    rows = (directory/"manifest").read_text().splitlines()
    tag, *meta = rows[0].split()
    writer, step, seed, issued, ranks, history, count, *starts = map(int, meta)
    assert starts == getattr(mixture, "batch_starts", [])
    version = 5 if starts else 4
    assert tag == f"NRAM{version}" and len(rows) == n+1
    assert (step, seed, issued, ranks, count) == (t, 123, allocated, n, len(live))
    assert history == writer or (prior is not None and history in prior)
    seen, bound, pieces = {}, set(), {}
    totals = Counter()
    histories = edges = 0
    for rank in range(n):
        assert int(rows[rank+1].split()[0]) == rank
        data = (directory/f"rank-{rank}.bin").read_bytes()
        assert data[:5] == b"NRAS" + bytes([version])
        at = 5

        def read(size, code="Q"):
            nonlocal at
            fields = struct.unpack_from(f"<{size}{code}", data, at)
            at += size*8
            return fields

        assert read(7) == (writer, t, seed, issued, rank, ranks, history)
        assert list(read(len(starts))) == starts
        keys = sorted(set(labels.values())-{"bound"})
        totals.update(dict(zip(keys, read(len(keys), "q"))))
        while at < len(data):
            start = at
            members, bonds, retained = read(3)
            assert members > 0
            histories += retained
            edges += bonds
            ids = []
            for _ in range(members):
                i, kind, sites = read(3)
                assert i not in seen
                if mixture is None:
                    assert kind == 0 and sites == width
                else:
                    assert (kind, sites) == mixture.member(i)
                ids.append(i)
                read(3+sites*3)
                states = read(sites)
                assert sum(states) == states[active] and states[active] in (0, 1)
                if mixture is not None and not mixture.editable(i):
                    assert not any(states)
                seen[i] = states[active]
                assert sorted(read(sites)) == list(range(sites))
            assert ids == sorted(ids)
            for _ in range(bonds):
                i, a, j, b = read(4)
                assert i in ids and j in ids and i != j
                if mixture is None:
                    assert {a, b} == {0, 1}
                else:
                    assert mixture.bond(i, a, j, b)
                bound.update((i, j))
            read(retained*8)
            pieces[ids[0]] = sha256(data[start:at]).hexdigest()
        assert at == len(data)
    assert edges == links and set(seen) == live
    checksum = digest([f"{i} {pieces[i]}" for i in sorted(pieces)])
    return writer, seen, bound, dict(totals), histories, checksum


def edits(rows, key):
    items = [int(i) for row in rows if row[key] != "-" for i in row[key].split(",")]
    assert len(items) == len(set(items))
    return set(items)


def derive(mode, before, t, rows, rates=None, mixture=None):
    states, bound, allocated, edges, switches = before
    mean, loss = rates if rates is not None else (2.5, 1.5e6 if mode in stateful else 1e12)
    if hasattr(mixture,"sources"):
        assert allocated == len(mixture.issued)
        for order,kind in enumerate(mixture.sources):
            count = births(t-1,mixture.mean(kind,mean),order)
            mixture.issued.extend([kind]*count)
        born = len(mixture.issued)-allocated
    else:
        born = births(t-1, mean) if mode != "empty" else 0
    issued = set(range(allocated, allocated+born))
    if mode == "birth":
        retired = set()
    elif hasattr(mixture, "sinks"):
        retired = set()
        for i, state in states.items():
            kind = mixture.member(i)[0]
            if i in bound or kind not in mixture.sinks or (kind in mixture.selective and not state):
                continue
            rate = loss/2**mixture.sinks.index(kind)
            if next(stream(123, t-1, i, 0x73696e6b)) < 1-math.exp(-rate*3e-7):
                retired.add(i)
    else:
        p = 1-math.exp(-loss*3e-7)
        retired = {i for i, state in states.items() if (state or mode not in stateful)
                   and (mixture is None or mixture.retirable(i))
                   and i not in bound and next(stream(123, t-1, i, 0x73696e6b)) < p}
    created, removed = edits(rows, "created_ids"), edits(rows, "removed_ids")
    assert (created, removed) == (issued, retired), (mode, t, created, removed, issued, retired)
    formed = sum(int(row["associations"]) for row in rows)
    broken = sum(int(row["releases"]) for row in rows)
    return (set(states)-retired) | issued, allocated+born, edges+formed-broken, issued, retired


def observe(mode, labels, states, issued, retired, previous, newborn=None, mixture=None):
    old, _, _, _, previous_totals = previous
    changed = 0
    for i, state in states.items():
        if i in issued:
            assert state == (int(mode in stateful) if newborn is None else newborn)
        else:
            assert state >= old[i]
            changed += state-old[i]
    if mode not in stateful:
        assert not changed and not any(states.values())
    expected = previous_totals.copy()
    if hasattr(mixture,"sources"):
        for i in issued:
            expected[mixture.creation[mixture.issued[i]]] += 1
        for i in retired:
            expected[mixture.removal[mixture.issued[i]]] -= 1
        if changed:
            expected["changed"] += changed
        return expected
    first, other = mixture.losses(retired) if hasattr(mixture, "sinks") else (len(retired), 0)
    for key, value in (("added", len(issued)), ("lost", -first), ("other", -other), ("changed", changed)):
        if key in labels:
            expected[labels[key]] += value
    return expected


def physical(mode, labels, dest, n, start, end, checkpoints, detail,
             rates=None, prior=None, period=2, *, width=None, active=-1, newborn=None, mixture=None):
    width = width or modes[mode]
    events = [table(dest/f"events-{r}.tsv") for r in range(n)]
    for rows in events:
        assert [int(x["step"]) for x in rows] == list(range(start, end+1))
    frames, observations = {}, {}
    for offset, rows in enumerate(zip(*events)):
        t = start+offset
        if offset == 0:
            previous = checkpoints[t][0]
            states, bound, issued, bonds, totals = previous
            assert not edits(rows, "created_ids") and not edits(rows, "removed_ids")
            live, created, removed = set(states), set(), set()
        else:
            previous = checkpoints[t-1][0]
            live, issued, bonds, created, removed = derive(mode, previous, t, rows, rates, mixture)
        if hasattr(mixture,"sources"):
            assert {(r["sources"],r["sinks"]) for r in rows} == {mixture.schema()}
            counts = Counter(mixture.issued[i] for i in created)
            expected = tuple(counts[k] for k in mixture.sources)
            assert {tuple(map(int,r["birth_counts"].split(","))) for r in rows} == {expected}
            assert all(mixture.retirable(i) for i in set(range(issued))-live)
        elif hasattr(mixture, "sinks"):
            assert {(r["source_kind"],r["source_sites"],r["sinks"]) for r in rows} == {mixture.schema()}
            assert all(mixture.retirable(i) for i in set(range(issued))-live)
        elif mixture is not None and mixture.kind != mixture.sink:
            fields = ("source_kind", "source_sites", "sink_kind", "sink_sites")
            assert {tuple(int(r[k]) for k in fields) for r in rows} == {
                (*mixture.member(mixture.kind), *mixture.member(mixture.sink))}
            assert set(range(issued))-live <= {mixture.sink}
        else:
            assert {int(r["sites"]) for r in rows} == {width}
            if mixture is not None:
                assert {int(r["edit_kind"]) for r in rows} == {mixture.kind}
        assert {int(r["allocated"]) for r in rows} == {issued}
        assert sum(int(r["particles"]) for r in rows) == len(live)
        assert sum(int(r["bonds"]) for r in rows) == bonds
        if offset or start == end:
            writer, states, bound, counters, kept, checksum = inspect(
                dest, t, n, width, labels, issued, live, bonds, prior if not offset else None, active, mixture)
            if offset:
                totals = observe(mode, labels, states, created, removed, previous, newborn, mixture)
            assert counters == totals, (dest, t, counters, totals)
            state = (states, bound, issued, bonds, totals)
            record = state, kept, checksum
            if not offset and prior is not None:
                # An immediate rate edit may retire old contact probabilities.
                assert state == previous
                checkpoints[t] = record
            else:
                assert checkpoints.setdefault(t, record) == record, (dest, t, record, checkpoints[t])
            detail.writerow([dest.parent.name, dest.name, t, writer, issued, len(live), len(created),
                             len(removed), bonds, len(bound), sum(states.values()), kept, checksum])
        if dest.name == "one" or t in (start, end) or t % period == 0:
            frames[t] = sorted(live)
        values = Counter(totals)
        values[labels["bound"]] += bonds
        if t == 0 and len(values) == 1:
            values = Counter(dict.fromkeys(values, 0))
        if t or len(values) == 1:
            observations[t] = dict(values)

    for rank in range(n):
        traffic = table(dest/f"traffic-{rank}.tsv")
        profile = table(dest/f"exchange-{rank}.tsv")
        assert len(traffic) == len(profile) == end-start
        for t, (flow, cost) in enumerate(zip(traffic, profile), start+1):
            assert int(flow["step"]) == int(cost["step"]) == t
            assert int(cost["allgather_calls"]) == 2*int(flow["flags"])
            assert int(cost["alltoall_calls"]) == 2*int(flow["rounds"])
            if n == 1:
                assert int(flow["bytes"]) == 0
    merged = validate(dest, n, start, end, "", frames)
    names, *observed = list(csv.reader(merged["observables"]))
    assert names[1:] == sorted(set(labels.values()))
    assert len(observed) == len(observations)
    for row, (t, expected) in zip(observed, observations.items()):
        assert abs(float(row[0])/3e-7-t) < 1e-5
        actual = dict(zip(names[1:], map(int, row[1:])))
        assert actual == expected, (dest, t, expected, actual)
    for row in merged["domains"]:
        t, i, kind, _, _, _, _, endpoints = row.split("\t")
        states = [int(s.split(",")[3]) for s in endpoints.split("|")]
        assert (int(kind), len(states)) == ((0, width) if mixture is None else mixture.member(int(i)))
        expected = [0]*len(states)
        expected[active] = checkpoints[int(t)][0][0][int(i)]
        assert states == expected
    return merged, frames


def interval(full, folder, start, end, frames):
    sample = {}
    sample["domains"] = [row for row in full["domains"] if int(row.split("\t")[0]) in frames]
    sample["changes"] = [row for row in full["changes"] if start < int(row.split(",")[0][4:]) <= end]
    for key in ("counts", "observables"):
        sample[key] = [full[key][0]]+[row for row in full[key][1:]
                                      if start <= round(float(row.split(",")[0])/3e-7) <= end]
    sample["histogram"] = []
    for row in full["histogram"]:
        if row.startswith("Time (s): "):
            t = round(float(row.split()[-1])/3e-7)
        if start <= t <= end:
            sample["histogram"].append(row)
    sample["cif"] = canonical_cif(merge("merge-cif", "--ranks", 1, "--step", end, folder/"one/PDB"),
                                  frames[end])
    sample["transitions"] = full["transitions"][start:end+1]
    return sample


def compare(mode, sphere, out, detail, result, history):
    folder, labels = setup(mode, sphere)
    path = folder/"model.inp"
    sparse = path.read_text()
    initial = {name: int(name in ("added", "lost"))*2 for name in set(labels.values())-{"bound"}}
    checkpoints = {0: (({0: 0, 1: 0}, set(), 2, 0, initial), 0, "")}
    for label, layout, workers, start, end, parent, hierarchical in layouts:
        path.write_text(sparse.replace("trajWrite = 2", "trajWrite = 1") if label == "one" else sparse)
        dest, n = run(folder, start, end, label, layout, workers, parent, hierarchical=hierarchical)
        merged, frames = physical(mode, labels, dest, n, start, end, checkpoints, detail)
        if label == "one":
            full = merged
        else:
            expected = interval(full, folder, start, end, frames)
            for key in outputs:
                assert merged[key] == expected[key], (folder, label, key)
        out.writerow([folder.name, label, n, workers, start, end,
                      *(digest(merged[k]) for k in outputs)])
        result.flush()
        history.flush()


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    if os.getenv("STATELESS_TWO", "0") == "1":
        modes = dict.fromkeys(("empty", "birth", "replace"), 2)
    with (root/"turnover.tsv").open("w") as result, (root/"turnover_components.tsv").open("w") as history:
        out = csv.writer(result, delimiter="\t", lineterminator="\n")
        detail = csv.writer(history, delimiter="\t", lineterminator="\n")
        out.writerow(["case", "run", "ranks", "threads", "start", "end", *outputs])
        detail.writerow(("case run step writer allocated live created removed bonds bound "
                         "active retained components").split())
        for sphere in (False, True):
            for mode in modes:
                compare(mode, sphere, out, detail, result, history)
    print(len(modes)*len(layouts)*2, "matched turnover segments")
