"""Audit the original 9ta and candidate 9va tables affected by #566 and #567."""
import csv
from hashlib import sha256
import io
from pathlib import Path
import sys
from zipfile import ZipFile, ZIP_DEFLATED


def records(f):
    return list(csv.DictReader(f, delimiter="\t"))


def table(path):
    with path.open() as f:
        return records(f)


def digest(data):
    return sha256(data).hexdigest()


def schedule(row, main, interval):
    first, last = int(row["start"]), int(row["end"])
    steps = set(range(first + 1, last + 1))
    return {last} | {t for t in steps if t % main == 0 or (interval and t % interval == 0)}


def content_check(root, row, archives, group):
    """Reconstruct each candidate digest from the raw output at capture."""
    folder = root / row["variant"] / row["seed"] / row["case"]
    n = int(row["ranks"])
    files = []
    assert set(folder.glob("restart-*")) == {folder/f"restart-{t}" for t in archives}
    for t in archives:
        path = folder/f"restart-{t}"
        manifest = path/"manifest"
        assert manifest.read_text().splitlines()[0].split()[2:] == [str(t), row["seed"], str(n)]
        expected = {manifest} | {path/f"rank-{i}.bin" for i in range(n)}
        assert set(path.iterdir()) == expected
        files.extend(expected)
    if group:
        frames = list((folder/"COMPLEXES").glob("*.json"))
        assert len(frames) == int(group["json"])
        entries = "".join(f"{digest(f.read_bytes())} {f.relative_to(folder)}\n"
                          for f in sorted(files + frames))
        assert digest(entries.encode()) == group["files_sha256"]


def key(row):
    return tuple(row[k] for k in ("variant", "seed", "case", "ranks"))


def check(test, old, new, folder):
    if test == "gui_reactions_forms":
        assert len(new["forms.tsv"]) == 50 and len(new["frames.tsv"]) == 17
        assert all(r["pass"] == "1" for r in new["forms.tsv"])
        for values, expected in ((old, "8"), (new, "-")):
            cases = {r["case"]: r for r in values["frames.tsv"]}
            for name in ("sink", "labeled-sink"):
                row = cases[name]
                assert row["header_errors"] == "(5, 2),(8, 2)" and row["frames"] == "11"
                assert row["different"] == "-" and row["reordered"] == expected
                row["reordered"] = "checked"
        return 0, 0, 0, 2
    changed = []
    for values, main in ((old, 8), (new, 6)):
        groups = {key(r): r for r in values.get("snapshots.tsv", [])}
        if groups:
            assert len(groups) == len(values["snapshots.tsv"]) == len(values["output.tsv"])
        checkpoints = {}
        for row in values["output.tsv"]:
            group = groups.get(key(row))
            interval = int(group["period"]) if group else None
            archives = schedule(row, main, interval)
            checkpoints[key(row)] = len(archives)
            if group:
                assert int(group["archives"]) == len(archives)
            n = int(row["ranks"])
            expected = 2*n + (n+1)*len(archives) + int(row["tables"]) if row["case"] == "disabled" else 0
            assert int(row["checksums"]) == expected
            if folder is not None and main == 6:
                content_check(folder, row, archives, group)
        changed.append(checkpoints)
    # Any difference must be confined to a schedule-derived inventory.
    disabled = snapshots = 0
    for a, b in zip(old["output.tsv"], new["output.tsv"]):
        if a["checksums"] != b["checksums"]:
            assert a["case"] == b["case"] == "disabled"
            disabled += 1
            a["checksums"] = b["checksums"] = "checked"
    for a, b in zip(old.get("snapshots.tsv", []), new.get("snapshots.tsv", [])):
        if changed[0][key(a)] != changed[1][key(b)]:
            assert a["files_sha256"] != b["files_sha256"]
            snapshots += 1
            for field in ("archives", "files_sha256"):
                a[field] = b[field] = "checked"
    return len(new["output.tsv"]), disabled, snapshots, 0


def audit(z, pbs):
    here = Path(__file__).resolve().parent.parent
    ledgers = {name: table(here/name/"queue.tsv") for name in ("9ta", "9va")}
    jobs = {name: {r["test"]: r["job"] for r in runs} for name, runs in ledgers.items()}
    receipts = {r["job"]: r for r in table(here/"9va/receipts.tsv")}
    original = table(here/"9ta/comparison.tsv")
    tests = {r["test"] for r in table(here/"9va/driver_corrections.tsv") if r["issue"] in ("566", "567")}
    assert len(tests) == 11
    lines = ["test\tbefore\tcandidate\ttables\tchanged_tables\toutputs\tdisabled\tgroup_archives\tordered_sinks"]
    totals = [0]*6
    for test in sorted(tests):
        previous, current = (jobs[stage][test] for stage in ("9ta", "9va"))
        assert receipts[current]["state"] == "F" and receipts[current]["exit"] == "0"
        cases = [r for r in original if r["test"] == test]
        values, changed = [{}, {}], 0
        for case in cases:
            name = case["file"]
            entries = []
            for i, job in enumerate((previous, current)):
                path = f"{job}.bcm11/{name}"
                if pbs is not None:
                    z.write(pbs/path, path)
                    data = (pbs/path).read_bytes()
                else:
                    data = z.read(path)
                entries.append(data)
                values[i][name] = records(io.StringIO(data.decode()))
            assert digest(entries[0]) == case["observed"] == case["expected"]
            if entries[0] != entries[1]:
                assert name in ("output.tsv", "snapshots.tsv", "frames.tsv")
                assert entries[0].splitlines()[0] == entries[1].splitlines()[0]
                changed += 1
        folder = pbs / (current + ".bcm11") if pbs is not None else None
        results = [len(cases), changed, *check(test, *values, folder)]
        assert values[0] == values[1], test
        totals = [a+b for a, b in zip(totals, results)]
        lines.append("\t".join(map(str, [test, previous, current, *results])))
    assert totals == [48, 19, 676, 90, 408, 2], totals
    assert len(z.namelist()) == 96
    return "\n".join(lines)+"\n"


if __name__ == "__main__":
    assert __debug__ and len(sys.argv) in (1, 3)
    if len(sys.argv) == 3:
        pbs, out = map(Path, sys.argv[1:])
        with ZipFile(out/"observer-tables.zip", "x", ZIP_DEFLATED) as z:
            result = audit(z, pbs)
        (out/"observers.tsv").write_text(result)
    else:
        out = Path(__file__).resolve().parent
    with ZipFile(out/"observer-tables.zip") as z:
        assert audit(z, None) == (out/"observers.tsv").read_text()
    print("11 observers, 48 frozen comparisons, 676 outputs and 2 ordered sink traces verified")
