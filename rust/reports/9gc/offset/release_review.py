"""Attribute the three strict 9gc table differences to the #237 release fix."""
import csv
import hashlib
from io import StringIO
from pathlib import Path
import subprocess
import sys

here = Path(__file__).resolve().parent
stage = here.parent
frozen = stage.parent/"9gu"
solver = "a83097922c79c07b24170c99dc6419d4c9f94691"
revisions = {"before": "ba2eccee31ee90d0bb25162891cff50b035375de",
             "after": "3bb953ac281d9c388709046b3db796500ab0fd4e"}
changes = {"competition": [18], "concurrent": [16, 24], "crossing": [19, 20, 21, 22, 23]}


def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def strict():
    """The original checker must still report precisely the same failed comparisons."""
    expected = (here/"strict.txt").read_text()
    result = subprocess.run([sys.executable, "-B", str(frozen/"compare.py"), "9gc"],
                            capture_output=True, text=True)
    assert result.returncode == 1
    assert result.stdout + result.stderr + "exit=1\n" == expected, result
    lines = [line for line in expected.splitlines() if line.startswith("Review ")]
    assert lines == [
        "Review ('competition', 'competition.tsv') changed output 318664 318994",
        "Review ('concurrent', 'concurrent.tsv') changed output 318658 318989",
        "Review ('crossing', 'crossing.tsv') changed output 318669 318999",
    ]
    print(expected, end="")


def compare_rows(test, before, after):
    assert len(before) == len(after) == (32 if test == "concurrent" else 24)
    differences = []
    for n, (old, new) in enumerate(zip(before, after), 1):
        assert list(old) == list(new)
        if old == new:
            continue
        assert old["case"] == "cycle" and old["result"] == "rounding" and new["result"] == "same"
        assert old["xyz"] in ("3", "7") and new["xyz"] == "-"
        columns = [k for k in old if old[k] != new[k]]
        for key in columns:
            if key in ("result", "xyz"):
                continue
            if key in ("from_cpp", "to_cpp"):
                assert old[key] == "0" and new[key] == "1"
            else:
                assert key in ("max_delta", "fresh_delta", "import_delta", "return_delta")
                assert 0 < float(old[key]) <= 1e-6 and new[key] == "0"
        field = "max_delta" if test == "crossing" else "fresh_delta"
        assert field in columns
        differences.append([test, n, old.get("seed", "-"), old.get("direction", "-"),
                            old.get("gap", "-"), old["xyz"], old[field], new[field],
                            ",".join(columns)])
    assert [r[1] for r in differences] == changes[test]
    return differences


def verify_pairs(baseline):
    assert len(baseline) == len({(r["test"], r["file"]) for r in baseline}) == 62
    for row in baseline:
        assert row["same"] == str(int(row["previous"] == row["current"]))
    delta = {r["test"]: r for r in baseline if r["same"] == "0"}
    assert set(delta) == changes.keys() and sum(r["same"] == "1" for r in baseline) == 59
    records = rows(here/"queue.tsv")
    receipts = rows(here/"receipts.tsv")
    assert len(records) == len(receipts) == 6
    sources = {}
    for job, receipt in zip(records, receipts):
        assert all(job[k] == receipt[k] for k in ("job", "test", "queue"))
        assert receipt["state"] == "F" and receipt["exit"] == "0" and receipt["ended"] != "-"
        name = job["test"]
        point, test = name.split("_")
        rev = revisions[point]
        assert job["script"] == "rust/pbs/site_switch.pbs"
        assert job["variables"] == (f"REVISION={rev},DRIVER={solver},"
                                    f"REFERENCE_JOB=316507.bcm11,SUITE={test}")
        assert test in changes and name not in sources
        lines = (here/(name+".log.txt")).read_text().splitlines()
        assert lines[:2] == ["Testing "+rev, "Driver "+solver] and lines[-1] == "exit=0"
        assert lines[2].endswith("/316507.bcm11/cpp: OK")
        manifest = (here/(name+".sha256")).read_text().splitlines()
        sources[name] = {p: h for h, p in (line.split("  ./", 1) for line in manifest)}
        assert len(sources[name]) == len(manifest) and "rust/pbs/site_switch.pbs" in sources[name]
    out = StringIO()
    writer = csv.writer(out, delimiter="\t", lineterminator="\n")
    writer.writerow("test row seed direction gap old_xyz_step old_delta new_delta changed_columns".split())
    for test in changes:
        old, new = sources["before_"+test], sources["after_"+test]
        assert old.keys() == new.keys()
        assert {p for p in old if old[p] != new[p]} == {"rust/src/assembly.rs", "rust/src/sphere.rs"}
        original = here/f"before_{test}.tsv"
        fixed = here/f"after_{test}.tsv"
        control, = [r for r in rows(frozen/"tables.tsv") if r["test"] == test]
        actual, = [r for r in rows(stage/"tables.tsv") if r["test"] == test]
        assert control["file"] == actual["file"] == delta[test]["file"] == test+".tsv"
        assert control["omitted_columns"] == "-"
        assert digest(original) == control["comparison_sha256"] == delta[test]["previous"]
        assert digest(fixed) == actual["sha256"] == delta[test]["current"]
        writer.writerows(compare_rows(test, rows(original), rows(fixed)))
    return out.getvalue()


def verify(baseline):
    strict()
    assert verify_pairs(baseline) == (here/"changes.tsv").read_text()
    print("Strict comparison remains 367 byte matches, 6 normalized matches and 3 changed tables")
    print("The parent and #237 reproduce all 80 rows on each side, with 8 coordinate corrections")


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 1:
        raise SystemExit("Use python3 -B release_review.py")
    verify(rows(stage/"baseline.tsv"))
