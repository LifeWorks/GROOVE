"""Compare multi-template rigid continuations, including rank-independent component records."""
import csv
from hashlib import sha256
import shutil
import struct
import sys

from domain_assemblies import root, fixtures, templates, run, validate, metrics, digest, table

cases = ("box", "sphere", "wide_box", "wide_sphere")
edits = ("hold", "D", "E", "fast")
sizes = (1, 1, 1, 16, 12)
# label, grid, workers, start, end, source, edit count, comparison
runs = (
    ("one", "1x1x1", 1, 0, 1, None, 0, None),
    ("four", "2x2x1", 1, 0, 1, None, 0, "one"),
    ("slow", "1x2x1", 2, 1, 1, "four", 1, None),
    ("first", "2x1x2", 1, 1, 1, "slow", 2, None),
    ("both", "1x3x1", 1, 1, 1, "first", 3, None),
    ("ready", "1x1x2", 2, 1, 1, "both", 4, None),
    ("direct", "1x1x1", 1, 1, 10, "one", 4, None),
    ("hybrid", "1x2x1", 2, 1, 10, "four", 4, "direct"),
    ("staged", "2x2x1", 1, 1, 10, "ready", 4, "direct"),
    ("partial", "1x1x1", 1, 1, 4, "one", 2, None),
    ("advanced", "2x1x2", 1, 1, 4, "first", 2, "partial"),
    ("add_later", "1x2x1", 2, 4, 4, "advanced", 3, None),
    ("again", "1x3x1", 1, 4, 4, "add_later", 4, None),
    ("final", "1x1x1", 1, 4, 10, "partial", 4, None),
    ("final_many", "2x2x1", 1, 4, 10, "again", 4, "final"),
    ("tail", "1x1x2", 2, 7, 10, "final_many", 4, "final"),
)
fields = ("domains", "changes", "counts", "histogram", "observables", "cif", "transitions")


def setup(name):
    wide = name.startswith("wide")
    folder = root/name
    folder.mkdir()
    for kind in "ABC":
        shutil.copy(templates/"hetTrimer"/(kind+".mol"), folder)
    shutil.copy(fixtures/"trimers/shared-both.txt", folder/"coords")
    text = (fixtures/"trimers/shared-cycle.inp").read_text()
    text = text.replace("start parameters", "start parameters\n    assocDissocWrite = true")
    text = text.replace("restartWrite = 10", "restartWrite = 1").replace("pdbWrite = 1000000", "pdbWrite = 1")
    if name.endswith("sphere"):
        text = text.replace("WaterBox = [321.47, 321.47, 321.47]", "isSphere = true\n    sphereR = 15")
    else:
        text = text.replace("321.47", "24.0")
    eq = "A(a1) + B(b2) <-> A(a1!1).B(b2!1)"
    tail = text.split(eq)[1].split("end reactions")[0]
    if not wide:
        text = text.replace("onRate3Dka = 1e7", "onRate3Dka = 1")
    (folder/"model.inp").write_text(text)
    for label, on, off in [("hold","100","0"), ("fast","1e7","1e9")]:
        (folder/(label+".inp")).write_text(
            f"start reactions\n{eq}\nonRate3Dka={on}\noffRatekb={off}\nend reactions\n")
    for k, count in zip("DE", sizes[3:]):
        mol = (folder/"B.mol").read_text().replace("Name = B", "Name = "+k)
        group = ""
        products = ""
        for first in ["A(a1", k+"(b1"]:
            clause = eq.replace("A(a1",first).replace("B(",k+"(")
            if wide:
                clause = clause.replace("b2)", "b2,x~P,y~P)").replace("b2!1)", "b2!1,x~P,y~P)")
            products += clause + tail + "    observeLabel = added_bonds\n"
        if wide:
            extra = "x 0.15 0.1 0.05\ny -0.1 0.2 -0.2\n"
            if k == "E":
                extra += "i 0.2 0.3 0.4\nj 0.4 0.3 0.2\nk 0.1 0.3 0.4\n"
            mol = mol.replace("# bonds",extra+"# bonds")+"\nstate = x~U~P\nstate = y~U~P\n"
            group = "(x~U,y~P)"
            products += f"{k}(x~U) -> {k}(x~P)\n    rate = 1e10\n    observeLabel = changed_{k}\n"
        (folder/(k+".mol")).write_text(mol)
        (folder/(k+".inp")).write_text(
            f"start molecules\n{k} : {count}{group}\nend molecules\nstart reactions\n{products}end reactions\n")
    return folder


def inspect(case, dest, t, n, prefix, identities, introduced, group_sizes=sizes, counters=0,
            expected_counters=None):
    """Read the saved clocks, visits and per-edge weights before hashing each component."""
    folder = dest/f"restart-{t}"
    lines = (folder/"manifest").read_text().splitlines()
    version = 3 if prefix else 2
    assert lines[0].split()[0] == "NRAM"+str(version)
    writer, step, seed, count, ranks, *extra = map(int, lines[0].split()[1:])
    assert identities.setdefault(prefix, writer) == writer and len(set(identities.values())) == len(identities)
    kinds = 3+min(2,max(prefix-1,0))
    assert step == t and seed == 123 and count == sum(group_sizes[:kinds]) and ranks == n
    last = list(map(int, lines[1:1+kinds]))
    assert len(lines) == 1+kinds+n and all(0 <= v <= t for v in last)
    assert len(extra) == int(bool(prefix))
    history = extra[0] if extra else writer
    assert history in identities.values()
    assert case in cases
    wide = case.startswith("wide")
    pieces, ids, histories, edges = {}, {}, 0, 0
    totals = [0] * counters
    for rank in range(n):
        data = (folder/f"rank-{rank}.bin").read_bytes()
        assert data[:5] == b"NRAS"+bytes([version])
        words = iter(struct.iter_unpack("<Q",data[5:]))
        offset = 5

        def get():
            nonlocal offset
            offset += 8
            return next(words)[0]

        def read(total):
            return [get() for _ in range(total)]

        assert read(6+len(extra)) == [writer,step,seed,count,rank,n,*extra]
        for j, value in enumerate(read(counters)):
            totals[j] += value if value < 2**63 else value - 2**64
        if wide:
            read(kinds-3)
        for clock in last:
            assert get() == clock
            read(400)
            for _ in range(20):
                read(get())
        while offset < len(data):
            begin = offset
            members, links, retained = read(3)
            assert members > 0
            histories += retained
            edges += links
            ordered = []
            for _ in range(members):
                i, kind, sites = read(3)
                assert i not in ids and kind < kinds
                expected = (4 if kind == 3 else 7) if wide and kind >= 3 else 2
                assert sites == expected
                ids[i] = kind
                ordered.append(i)
                read(3+3*sites)
                states = read(sites)
                if wide and kind >= 3:
                    assert states[2:4] == [int(t>introduced[kind]),1], (dest,kind,t,states)
                assert sorted(read(sites)) == list(range(sites))
            assert ordered == sorted(ordered)
            # Each clock times a component's occupancy of a template.
            # A new member can later inherit an older component clock.
            shared = None
            for i in ordered:
                clocks = read(kinds)
                if shared is not None:
                    assert clocks == shared, (dest,t,ordered,clocks,shared)
                shared = clocks
                if t == introduced[ids[i]]:
                    assert clocks == [t]*kinds, (dest,t,i,clocks)
                for k, clock in enumerate(clocks):
                    assert introduced[k] <= clock <= t, (dest,t,i,k,clocks)
            read(4*links+8*retained)
            pieces[ordered[0]] = sha256(data[begin:offset]).hexdigest()
        assert offset == len(data)
    if expected_counters is not None:
        assert totals == expected_counters, (dest, t, totals, expected_counters)
    assert [ids[i] for i in range(count)] == [k for k in range(kinds) for _ in range(group_sizes[k])]
    return writer, history, histories, edges, digest([f"{i} {pieces[i]}" for i in sorted(pieces)])


def compare(name, out, records, file, detail):
    folder = setup(name)
    seen, results, checkpoints = {}, {}, {}
    for label, shape, threads, start, end, parent, prefix, reference in runs:
        kinds = "ABCDE"[:3+min(2, max(0, prefix-1))]
        count = sum(sizes[:len(kinds)])
        inserted = (0,0,0,1,4 if label in ("add_later","again","final","final_many","tail") else 1)
        dest, n = run(folder, start, end, label, shape, threads, parent, edits[:prefix],
                      hierarchical=label in ("staged","hybrid","final_many"))
        totals = metrics(dest, n, start, end, count)
        data = validate(dest, n, start, end, kinds)
        assert len(data["domains"]) == (end-start+1)*count
        if parent:
            previous = [s for s in results[parent]["domains"] if int(s.split()[0]) == start]
            assert data["domains"][:len(previous)] == previous
        if start == end:
            assert totals[:7] == [0]*7 and not data["changes"]
        if reference:
            expected = results[reference]
            if label == "tail":
                assert data["domains"] == expected["domains"][-count*(end-start+1):]
                assert data["changes"] == [s for s in expected["changes"] if int(s.split(",")[0][4:]) > start]
                assert data["cif"] == expected["cif"]
                assert data["transitions"] == expected["transitions"][-(end-start+1):]
                for field in ("counts", "observables"):
                    assert data[field] == expected[field][:1]+expected[field][-(end-start+1):]
            else:
                assert data.keys() == expected.keys()
                for field in data:
                    assert data[field] == expected[field], (label, field)
        results[label] = data
        for t in range(min(start+1,end), end+1):
            observed = inspect(name, dest, t, n, prefix, seen, inserted)
            w, h, retained, bonds, sha = observed
            assert h == w or (retained > 0 and t == start)
            if reference:
                assert observed == checkpoints[reference,t], (name,label,t)
            checkpoints[label,t] = observed
            records.writerow([name,label,t,n,count,*observed])
            detail.flush()
        fresh = [s for s in data["changes"] if ",BOND," in s and (",D," in s or ",E," in s)]
        out.writerow([name,label,n,threads,start,end,prefix,reference or "-",count,len(fresh),*totals,
                      *(digest(data.get(k,[])) for k in fields)])
        file.flush()
    assert len(seen) == 5
    assert any(",BOND," in s and (",D," in s or ",E," in s) for s in results["direct"]["changes"]), name
    if not name.startswith("wide"):
        assert checkpoints["one",1][2] > 0
        for label in ("slow","first","both","ready"):
            assert checkpoints[label,1][1] == seen[0]
            assert checkpoints[label,1][2] == checkpoints["one",1][2]
    print("Verified", name, len(results), "segments and", len(checkpoints), "checkpoints")


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 2:
        raise SystemExit("supply the PBS directory with assertions enabled")
    with (root/"rigid_additions.tsv").open("w") as file, (root/"rigid_components.tsv").open("w") as detail:
        out = csv.writer(file,delimiter="\t",lineterminator="\n")
        records = csv.writer(detail,delimiter="\t",lineterminator="\n")
        out.writerow(("case run ranks threads start end prefix reference population new_bonds regions associations "
                      "cross releases migrated migrated_linked replays rounds bytes max_bonds").split()+list(fields))
        records.writerow("case run step ranks population writer history retained bonds components".split())
        for case in cases:
            compare(case, out, records, file, detail)
    rows = table(root/"rigid_additions.tsv")
    assert len(rows) == len(cases)*len(runs)
    print(len(rows), "matched continuation segments")
