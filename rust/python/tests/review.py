"""Exercise the installed base wheel, then set the private study aside for offline readers."""
import csv
import json
import os
import shutil
import sys
from pathlib import Path
from importlib import metadata
import groove

sys.path.insert(0, os.environ["suite"])
from review12_cli import ID, NAMES, TIMES, verify, load, inventory

assert Path(groove.__file__).resolve().is_relative_to(Path(sys.prefix))
print("Installed", sys.executable, groove.__file__, metadata.version("groove-nerdss"))
before = inventory(Path("study"))


def refuses(fn, why, error=ValueError):
    try:
        fn()
    except error as exc:
        assert why in str(exc), (why, str(exc))
        print(f"Expected {type(exc).__name__}", str(exc)[:132])
    else:
        raise AssertionError(f"Expected rejection for {why}")


def check(ex, expected):
    assert ex.plan["id"] == ID
    catalog = ex.columns()
    assert [c["column"] for c in catalog["columns"]] == NAMES
    assert [c["role"] for c in catalog["columns"]] == ["planned", "post_hoc", "post_hoc"]
    view = ex.review(columns=NAMES)
    assert view == expected
    assert view["analysis"]["job_id"] == os.environ["PBS_JOBID"]
    assert view["analysis"]["version"] == metadata.version("groove-nerdss")
    row = ex.review(columns=NAMES, row=2)
    assert row == load("row.json")
    assert row["columns"] == ex.review(columns=NAMES, time="3e-07")["columns"]
    assert ex.review(NAMES, last=True) == load("last.json")
    backward = ex.review([NAMES[2], NAMES[0]], row=2)
    assert [row["columns"][2], row["columns"][0]] == backward["columns"]
    assert ex.review([NAMES[1]])["columns"] == [view["columns"][1]]
    all_rows = ex.review_summary(view)
    assert len(all_rows) == 45
    for i in range(3):
        filename = Path("review-multi") / f"columns/{i+1:04}" / "summary.csv"
        with filename.open(encoding="utf-8",newline="") as f:
            for raw, typed in zip(csv.DictReader(f), all_rows[15*i:15*i+15], strict=True):
                assert typed["role"] == catalog["columns"][i]["role"]
                assert set(raw) == set(typed) - {"role"}
                for k,s in raw.items():
                    v = typed[k]
                    if v is None:
                        assert s == ""
                    elif type(v) is float:
                        assert v.hex() == float(s).hex()
                    else:
                        assert str(v) == s
    assert all(r["percent"] is None for r in all_rows if r["column"] == NAMES[2])
    assert [r["time_s"] for r in all_rows[:5]] == TIMES
    for kwargs, message in [
        ({"columns": []}, "nonempty"), ({"columns": [""]}, "nonempty"),
        ({"columns": NAMES*2}, "Repeated"), ({"row": 2, "last": True}, "one of"),
        ({"time": 3e-7}, "seconds"), ({"row": 0}, "one-based"), ({"time": "0.0000003"}, "time"),
    ]:
        refuses(lambda: ex.review(**kwargs),message)
    refuses(lambda: ex.review(NAMES[0]), "literal", TypeError)
    refuses(lambda: ex.review(last=1), "booleans",TypeError)
    print("PASS full, row, exact time, final, order, roles, 45 CSV rows, missing values")


plan = groove.Experiment("plan.json")
assert plan.columns()["verified_tasks"] == 0
refuses(plan.review, "no data")
live = groove.Experiment("study")
expected = load("all.json")
assert live.columns() == load("catalog.json") and live.columns()["verified_tasks"] == 9
check(live, expected)
verify(expected["columns"], Path("study"))
refuses(lambda: live.review(["A(C)"]), "exact count column")
assert live.review()["columns"] == expected["columns"][:1]
legacy = groove.Experiment("review")
assert legacy.columns()["source"] == "legacy"
assert legacy.review([NAMES[0]],row=2)["columns"] == live.review([NAMES[0]],row=2)["columns"]
refuses(lambda: legacy.review([NAMES[1]]),"full study")
partial = groove.Experiment("interrupted")
refuses(lambda: partial.review(NAMES),"incomplete study")
preview=partial.review(NAMES,partial=True)
assert not preview["complete"]
assert all(p["difference"] is None and p["percent"] is None for p in partial.review_summary(preview))
assert all(not c["local_slope"]["values"] for c in preview["columns"])
assert before == inventory(Path("study"))
# The export is moved into a new directory. New readers get no live path.
Path("study").rename("retained-live-controls")
archive = Path("Archive β")
archive.mkdir()
for name in ("review-multi","one-row","only-post","all.json","row.json","last.json"):
    Path(name).rename(archive / name)
primary = legacy.compare()
status = legacy.status()
os.chdir(archive)
assert not Path("study").exists() and not Path("../study").exists()
saved = groove.Experiment("review-multi")
check(saved, expected)
assert saved.review() == expected and saved.columns()["verified_tasks"] == 0
assert saved.status() == status and saved.compare() == primary
assert saved.summary() == groove.Experiment("../review").summary()
one = groove.Experiment("one-row")
assert one.review() == load("row.json") and one.review(row=2) == one.review()
refuses(lambda: one.review(row=1), "not exported")
refuses(lambda: one.review(last=True), "not exported")
post = groove.Experiment("only-post")
assert post.review()["columns"] == expected["columns"][2:]
refuses(post.compare, "planned column")
refuses(lambda: post.review([NAMES[0]]), "full study")
for kind,message in (
    ("index","incomplete review"), ("member","changed review member"),
    ("version","unknown experiment review format"), ("identity","wrong plan identity"),
    ("directory","index changed"), ("time","index changed"), ("swap","changed review member"),
):
    folder=Path("fault-"+kind)
    shutil.copytree("review-multi",folder)
    idx=folder/"index.json"
    first=folder/"columns/0001/comparison.json"
    if kind=="index":
        idx.rename(folder/"held.index.json")
    elif kind=="member":
        (folder/"sources.csv").rename(folder/"held.csv")
    elif kind=="swap":
        shutil.copyfile(folder/"columns/0002/comparison.json",first)
    else:
        doc=load(idx)
        if kind=="version":
            doc["format"]="groove-experiment-review/999"
        elif kind=="identity":
            doc["id"]="foreign"
        elif kind=="time":
            doc["times_s"][1]="0.0000003"
        else:
            doc["columns"][0]["directory"]="columns/0002"
        idx.write_text(json.dumps(doc))
    bad=groove.Experiment(folder)
    refuses(bad.review,message)
    refuses(bad.status,message)
assert not any(m in sys.modules for m in ("numpy","pandas","matplotlib","ionerdss","PyQt6","jupyter"))
print("PASS moved bundle, legacy, plan, interrupted, source unavailable, B8 rejections, no optional imports")
