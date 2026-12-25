"""Audit the fifth round's native table changes against the isolated revisions."""
import csv
from collections import Counter
from hashlib import sha256
from itertools import product
from pathlib import Path
import sys
from zipfile import ZipFile

here = Path(__file__).resolve().parent
solvers = ("initial", "shifted", "prior", "history", "candidate")
phases = ("first", "middle", "cut", "later", "full")
cases = tuple(product(("box", "sphere"), ("loss", "both"), ("17", "123"),
                      ("retune", "reopen", "released")))


def read(path):
    with (here / path).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def compare_inputs(out):
    old = {r["test"]: r for r in read("../9js/comparison.tsv")}
    new = {r["test"]: r for r in read("review/fourth.tsv")}
    to_check = sorted((here / "after").glob("*.tsv"))
    assert len(to_check) == 10
    for path in to_check:
        test = path.stem
        prior = path if "turnover_rates_box" in test else here / "before" / path.name
        for baseline, filename in ((old, prior), (new, path)):
            assert baseline[test]["observed"] == sha256(filename.read_bytes()).hexdigest()
            assert baseline[test]["dropped"] == "-"
        if test.startswith("site_switch_rigid_sequence"):
            count, expected, cols = 48, 3, {"direct_sha"}
        elif test == "site_switch_rigid_rates":
            count, expected, cols = 96, 9, {"sha256"}
        elif test == "point_workers_rigid_edits":
            count, expected, cols = 600, 66, {"full_sha256", "restart_sha256"}
        else:
            count, expected, cols = 144, (0 if prior == path else 54), {"sha256"}
        before, after = read(prior), read(path)
        assert len(before) == len(after) == count
        changes = 0
        for a, b in zip(before, after):
            assert a.keys() == b.keys()
            if a != b:
                assert {k for k in a if a[k] != b[k]} == cols and next(iter(a.values())) == "sphere"
                changes += 1
        assert changes == expected
        out.writerow([test, old[test]["job"], new[test]["job"], count, changes,
                      ",".join(sorted(cols)) if changes else "-"])
    name = "point_workers_rigid_rates_turnover"
    for baseline, filename in ((old, "before/rate_workers.tsv"), (new, "review/interrupted_control.tsv")):
        assert baseline[name]["observed"] == sha256((here / filename).read_bytes()).hexdigest()


def shifted(key):
    _, mode, seed, schedule = key
    return schedule == "released" and (mode == "both" or seed == "123")


def compare_snapshots(bundle, left, right, case, phase, output):
    def native(row):
        return bundle.read(row["native"]).decode().splitlines()
    old, new = native(left), native(right)
    assert old[0].split()[:2] == new[0].split()[:2] == ["NERDSS-RS", "44"]
    assert old[1:3] == new[1:3]
    count = int(old[1].split()[3])
    if left["solver"] == "initial":
        assert old[3+count:] == new[3+count:]
        assert case[0] == "sphere" and shifted(case)
        values = []
        for x, y in zip(old[3:3+count], new[3:3+count]):
            a, b = x.split(), y.split()
            assert len(a) == len(b) and a[:2] == b[:2]
            values.extend((int(a[0]), k, float(v)-float(u)) for k, (u, v) in enumerate(zip(a, b)) if u != v)
        assert values
        if phase in ("first", "middle", "cut"):
            assert len(values) == 1 and values[0][:2] == (1, 2)
            assert abs(abs(values[0][2]) - 1e-9) < 1e-14
        output.writerow([308, *case, phase, len(values), max(abs(v) for _, _, v in values), "-"])
    else:
        assert left["solver"] == "prior" and phase == "later" and shifted(case)
        slot = count + 5
        assert old[1:slot] == new[1:slot]
        a, b = old[slot].split(), new[slot].split()
        assert a[:-1] == b[:-1] and int(b[-1]) == int(a[-1]) + 1
        extra = list((Counter(new[slot+1:]) - Counter(old[slot+1:])).elements())
        assert len(new) == len(old)+1 and len(extra) == 1
        record = extra[0]
        tail = new[slot+1:]
        tail.remove(record)
        assert old[slot+1:] == tail
        # The occupied c/q pair can point in either direction. Check the
        # other two sites of those same particles in the saved encounter.
        assert old[1].split()[6] == "1"
        first, x, second, y = map(int, old[count+3].split())
        assert (first, second) == (0, 1) and {x, y} == {0, 1}
        assert list(map(int, record.split()[:4])) == [first, y, second, x]
        mobility, separation, weight = map(float, record.split()[4:])
        assert mobility == 40.71141889820825 and separation >= 0.729108 and weight == 1
        output.writerow([309, *case, phase, 0, 0, record])


def history(output):
    entries = read("review/rate_history.tsv")
    samples = {(r["solver"], (r["shape"], r["mode"], r["seed"], r["schedule"]), r["phase"]): r
               for r in entries}
    assert len(samples) == len(entries) == 600
    keys = {r[k] for r in entries for k in list(r)[6:]}
    with ZipFile(here / "review/states.zip") as z:
        assert len(keys) == len(z.namelist()) and keys == set(z.namelist())
        assert all(sha256(z.read(k)).hexdigest() == k for k in keys)
        for left, right, total in zip(solvers, solvers[1:], (15, 0, 6, 0)):
            changed = 0
            for key, phase in product(cases, phases):
                x, y = samples[left, key, phase], samples[right, key, phase]
                assert all(x[k] == y[k] for k in x if k not in ("native", "solver"))
                if x["native"] != y["native"]:
                    changed += 1
                    compare_snapshots(z, x, y, key, phase, output)
            assert changed == total
    return samples


def workers(samples):
    before, after = read("before/rate_workers.tsv"), read("review/rate_workers.tsv")
    prefix = read("review/interrupted_control.tsv")
    assert len(prefix) == 306 and after[:306] == prefix
    assert len(before) == len(after) == 432
    for version, table in (("initial", before), ("candidate", after)):
        for i, case in enumerate(cases):
            rows = table[18*i:18*(i+1)]
            codes = {r["part"]: (r["restart_sha256"], r["full_sha256"]) for r in rows}
            assert len(codes) == 18
            for row in rows:
                assert tuple(row[k] for k in ("shape", "variant", "seed", "schedule")) == case
                part = row["part"]
                ref = row["reference"]
                if ref != "-":
                    assert codes[ref] == codes[part]
                if part in ("imported", "return"):
                    continue
                label = part if ref == "-" else ref
                phase = {"parent": "first", "edit0": "middle", "edit1": "cut",
                         "direct": "full", "later": "later", "tail": "full"}[label]
                assert codes[part][0] == samples[version, case, phase]["native"], (version, case, part)
    changed = 0
    for i, (a, b) in enumerate(zip(before, after)):
        case = cases[i // 18]
        change = shifted(case) and (case[0] == "sphere" or a["part"] in ("later", "cut"))
        assert {k for k in a if a[k] != b[k]} == ({"full_sha256", "restart_sha256"} if change else set())
        changed += change
    assert changed == 60


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 2:
        raise SystemExit("check.py OUTPUT_DIRECTORY")
    folder = Path(sys.argv[1])
    with (folder / "controls.tsv").open("w") as f, (folder / "effects.tsv").open("w") as g:
        tables, events = [csv.writer(s, delimiter="\t", lineterminator="\n") for s in (f, g)]
        tables.writerow("test old new rows changes columns".split())
        events.writerow("issue shape mode seed schedule phase numbers max_delta record".split())
        compare_inputs(tables)
        workers(history(events))
    print("10 controls, 600 native states, 306 original and 432 repeated worker rows verified")
