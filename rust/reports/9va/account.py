"""Tie all 9va exceptions to the immutable inputs and independent records."""
from collections import Counter
import csv
import hashlib
import io
from pathlib import Path
import sys
from zipfile import ZipFile

HERE = Path(__file__).resolve().parent
BASE = HERE.parent


def read(data):
    return list(csv.DictReader(io.StringIO(data.decode()), delimiter="\t"))


def rows(name):
    return read((HERE/name).read_bytes())


def changes(info, before, after):
    tested = []
    for data, key in ((before, "expected"), (after, "observed")):
        assert hashlib.sha256(data).hexdigest() == info[key]
        tested.append(read(data))
    prior, current = tested
    assert len(prior) == len(current)
    assert all(list(a) == list(b) for a,b in zip(prior,current))
    delta = [(a,b) for a,b in zip(prior,current) if a != b]
    fields = Counter(k for a,b in delta for k in a if a[k] != b[k])
    assert fields
    return len(prior), delta, fields


def pc1(name, delta, field):
    probe = {r["case"]: r["old_count"] for r in rows("../9abv/channels.tsv") if r["state"] == "P"}
    expected = Counter()
    if name == "edits.tsv":
        for archive in ("9rq", "9rw"):
            for origin in ("cpp", "rust"):
                expected.update((c, archive, origin, "0") for c in probe)
    else:
        expected.update((c,) for c in probe)
    keys = []
    for a,b in delta:
        case = a["case"]
        assert a["step"] == "1" and a[field] == probe[case]
        assert int(b[field]) == 1 + int(a[field])
        keys.append((case, a["stage"], a["origin"], a["delay"]) if field == "histories" else (case,))
    assert Counter(keys) == expected


def differences():
    observers = {r["candidate"]: r for r in rows("../9abp/observers.tsv")}
    workers = {r["job"]: r for r in rows("../9abx/trees.tsv")}
    result = io.StringIO()
    writer = csv.writer(result, delimiter="\t", lineterminator="\n")
    writer.writerow("job test file rows changed_rows fields issues evidence disposition".split())
    reviewed = Counter()
    with ZipFile(HERE/"delta.zip") as current, ZipFile(BASE/"9ig/raw.zip") as old, \
         ZipFile(BASE/"9abp/observer-tables.zip") as outputs, ZipFile(BASE/"9abx/proof.zip") as trees, \
         ZipFile(BASE/"9aby/pairs.zip") as stages:
        for row in rows("updates.tsv"):
            if row["match"] == "1":
                continue
            job, test, name = [row[k] for k in ("job","test","file")]
            raw = "data/" + row["observed"]
            after = (current if raw in current.namelist() else old).read(raw)
            if row["source"] == "-":
                before = old.read("data/" + row["expected"])
            else:
                before = (BASE/row["source"]).read_bytes()
            total, delta, fields = changes(row, before, after)
            n = len(delta)
            if job in observers:
                assert outputs.read(f"{job}.bcm11/{name}") == after
                assert outputs.read(observers[job]["before"] + ".bcm11/" + name) == before
                stage = "9abp"
                expected = {"frames.tsv": {"reordered":2}, "snapshots.tsv": {"archives":n, "files_sha256":n},
                            "output.tsv": {"checksums":n}}
                assert fields == expected[name]
                if name == "frames.tsv":
                    issues, explanation = "497 567", "Both GUI sink trajectories now follow the original scheduled order."
                else:
                    issues, explanation = "522 566", "Requested restart period 8 aligns to 6 for observations every three steps."
            elif job in workers:
                stage = "9abx"
                assert trees.read(row["expected"]) == before and trees.read(row["observed"]) == after
                assert n == int(workers[job]["changed"]) and total == int(workers[job]["rows"])
                assert all(int(b["files"]) == int(a["files"])+1 for a,b in delta)
                issues, explanation = "528", "One additional transition_matrix_time.dat with both empty sections."
            elif job == "374212":
                stage = "9abr"
                assert before == (BASE/stage/"360294.tsv").read_bytes()
                assert after == (BASE/stage/"374212.tsv").read_bytes()
                assert fields == {"native":1, "variation":1} and n == 1
                assert delta[0][1]["variation"] == "time-origin"
                issues, explanation = "458 569", "The split release return preserves the original accumulated seconds in v53."
            elif job in ("374312", "374316"):
                stage = "9abw"
                assert after == (BASE/stage/(job+".tsv")).read_bytes()
                assert n == (8 if job == "374312" else 24)
                issues, explanation = "448 101", "A free recovery can participate in the same owner contact decision at step 5."
            elif name == "stages.tsv":
                stage = "9aby"
                assert stages.read(row["observed"]) == after
                assert fields == {"native":n, "text":n}
                assert n == {"374440":72, "374442":48, "374444":36}[job]
                issues, explanation = "448 571", "Preserve the B-C encounter and the schedule that supplied its original channel."
            else:
                assert job in ("374421","374423","374425","374458")
                stage = "9abv"
                field = "histories" if job == "374425" else "live"
                assert fields == {field:n}
                pc1(name, delta, field)
                issues, explanation = "448 570", "Each recoverable P cut retains channel zero. All other fields are identical."
            reviewed[stage] += 1
            writer.writerow([job, test, name, total, n,
                             " ".join(f"{k}={v}" for k,v in sorted(fields.items())), issues,
                             stage+"/README.md", explanation])
    assert reviewed == {"9abp":19, "9abr":1, "9abv":4, "9abw":2, "9abx":14, "9aby":3}
    return result.getvalue()


def ledger():
    jobs = rows("decisions.tsv")
    assert len(jobs) == len({d["job"] for d in jobs}) == len({d["test"] for d in jobs}) == 594
    assert all(r["scheduler"] == r["expected"] == r["shell"] for r in jobs)
    expected = [(d["job"], d["test"], d["expected"]) for d in jobs if d["expected"] != "0"]
    failures = rows("nonzero.tsv")
    assert [(r["job"],r["test"],r["exit"]) for r in failures] == expected and len(expected) == 26
    assert all(r["issues"] and (BASE/r["report"]).is_file() and r["disposition"] for r in failures)
    attempts = rows("attempts/issues.tsv")
    assert len(attempts) == 9 and {r["issue"] for r in attempts} == {"566","567","568","569","570"}
    comparison = rows("comparison.tsv")
    assert len(comparison) == 944
    matched = Counter((r["match"], r["dropped"] == "-") for r in comparison)
    assert matched == {("1", True):884, ("1", False):17, ("0", True):43}
    observed = {(r["job"], r["file"]) for r in comparison if r["match"] == "0"}
    expected = {(r["job"], f) for r in jobs if r["changes"] != "-" for f in r["changes"].split(",")}
    assert observed == expected and len({k for k,_ in observed}) == 35
    for name in ("differences.tsv", "nonzero.tsv"):
        assert all((BASE/r["evidence" if name.startswith("differences") else "report"]).is_file()
                   for r in rows(name))
    assert {(r["job"], r["file"]) for r in rows("differences.tsv")} == expected
    assert all(r["exit"] == "1" for r in rows("reviews/receipts.tsv"))
    assert len(rows("priorities.tsv")) == 359
    assert {r["priority"] for r in rows("priorities.tsv")} == {f"P{i}" for i in range(12)}
    print("594 scheduled outcomes, 26 planned nonzero, 9 earlier attempts, 43 changed tables in 35 jobs")


if __name__ == "__main__":
    assert __debug__
    if sys.argv[1:] == ["--render"]:
        print(differences(), end="")
    else:
        assert not sys.argv[1:]
        assert differences() == (HERE/"differences.tsv").read_text()
        ledger()
