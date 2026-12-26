"""Check the output difference at every changed deterministic worker entry."""
import csv
import hashlib
import io
import sys
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED

BASE = Path(__file__).resolve().parent.parent
RUN = BASE / "9va"
EXTRA = "transition_matrix_time.dat"
SURFACE = {"surface_workers": "332278", "surface_workers_frames": "332321"}


def digest(b):
    return hashlib.sha256(b).hexdigest()


def rows(b):
    return list(csv.DictReader(io.StringIO(b.decode()), delimiter="\t"))


def directory(test, row):
    if test in SURFACE:
        return Path(row["case"]) / row["label"]
    if test == "9oy_workers":
        return Path(row["mode"]) / (row["step"] + "-" + row["part"])
    return Path("-".join(list(row.values())[:list(row).index("part")])) / row["part"]


def fingerprint(path):
    return {str(f.relative_to(path)): digest(f.read_bytes()) for f in path.rglob("*") if f.is_file()}


def signature(files):
    return digest("".join(f"{v}  {k}\n" for k, v in sorted(files.items())).encode())


def sections(data):
    lines = data.decode().splitlines()
    assert len(lines) and len(lines) % 3 == 0
    assert all(a == "transition matrix for each mol type: " for a in lines[1::3])
    assert all(a == "lifetime for each mol type: " for a in lines[2::3])
    assert all(t.startswith("time: ") for t in lines[::3])
    times = [float(t[6:]) for t in lines[::3]]
    assert times == sorted(set(times)) and times[0] >= 0
    return len(times)


def entries():
    for row in rows((RUN / "updates.tsv").read_bytes()):
        test = row["test"]
        if row["match"] == "0" and ("workers" in test or test.startswith(("9hx_", "9ia_"))):
            yield row


def review(pbs, dst):
    capture = pbs is not None
    with ZipFile(dst / "proof.zip", "x" if capture else "r", ZIP_DEFLATED) as proof:
        saved = set()

        def read(key, produce):
            if capture and key not in saved:
                value = produce()
                proof.writestr(key, value)
            else:
                value = proof.read(key)
            saved.add(key)
            assert digest(value) == key
            return value

        def original(source, key):
            if source != "-":
                return (BASE / source).read_bytes()
            with ZipFile(BASE / "9ig/raw.zip") as z:
                return z.read("data/" + key)

        all_tables = list(entries())
        assert len(all_tables) == 14
        report = io.StringIO()
        writer = csv.writer(report, delimiter="\t", lineterminator="\n")
        writer.writerow("job test rows changed checked_files sections".split())
        for item in all_tables:
            job, test = item["job"], item["test"]
            root = pbs / (job + ".bcm11") if capture else None
            new = rows(read(item["observed"], lambda: (root / item["file"]).read_bytes()))
            old = rows(read(item["expected"], lambda: original(item["source"], item["expected"])))
            assert len(new) == len(old)
            field = "tree" if test == "9oy_workers" else "full_sha256"
            record = io.StringIO()
            if capture:
                out = csv.writer(record, delimiter="\t", lineterminator="\n")
                out.writerow("path prior full extra".split())
            else:
                records = iter(rows(proof.read(job + ".tsv")))
            n = blocks = files = 0
            for prev, row in zip(old, new):
                if prev == row:
                    continue
                path = directory(test, row)
                assert row.keys() == prev.keys()
                assert {k for k in row if prev[k] != row[k]} == (
                    {"files"} if test in SURFACE else {"files", field}), (job, path)
                assert int(prev["files"]) + 1 == int(row["files"])
                if capture:
                    actual = fingerprint(root / path)
                    assert len(actual) == int(row["files"]), (job, path)
                    full = signature(actual)
                    extra = actual.pop(EXTRA)
                    prior = signature(actual)
                    if test in SURFACE:
                        source = pbs / (SURFACE[test] + ".bcm11") / path
                        assert actual == fingerprint(source), (job, path, "surface")
                        assert actual["restart.rsdat"] == row["native"] and actual["rng_state"] == row["rng"]
                    out.writerow([path, prior, full, extra])
                else:
                    rec = next(records)
                    assert rec["path"] == str(path)
                    prior, full, extra = (rec[k] for k in ("prior", "full", "extra"))
                if test not in SURFACE:
                    assert row[field] == full and prev[field] == prior, (job, path, "file content")
                blocks += sections(read(extra, lambda: (root / path / EXTRA).read_bytes()))
                n += 1
                files += int(row["files"])
            if capture:
                proof.writestr(job + ".tsv", record.getvalue().encode())
            else:
                assert not list(records)
            saved.add(job + ".tsv")
            print(job, test, len(new), n, files, blocks, flush=True)
            writer.writerow([job, test, len(new), n, files, blocks])
        assert sorted(proof.namelist()) == sorted(saved)
        return report.getvalue()


if __name__ == "__main__":
    if len(sys.argv) == 3:
        dest = Path(sys.argv[2])
        result = review(Path(sys.argv[1]), dest)
        (dest/"trees.tsv").write_text(result)
    else:
        dest = BASE / "9abx"
    assert review(None, dest) == (dest/"trees.tsv").read_text()
