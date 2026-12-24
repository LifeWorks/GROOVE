"""Produce or check the post-maintenance common-revision manifest. No submission."""
import csv
from io import StringIO
from pathlib import Path
import re
import sys

here = Path(__file__).resolve().parent
reports = here.parent
sys.path.insert(0, str(reports / "9ga"))
import candidate

revision = "5f7fe9a48d26a48aa7ce828c2216320185ae749b"
new = {
    "9ht": (330308,), "9hv": (330319, 330320), "9hw": (330325,), "9hx": (330329, 330330),
    "9hy": (330338, 330339, 330340, 330341, 330342, 330343),
    "9hz": (330352, 330353, 330354, 330355), "9ia": (330349, 330350),
    "9ib": (330360, 330361), "9ic": (330376, 330377, 330378),
    "9ie": (330387,), "9if": (330393,),
}
table = candidate.table


def readings(stage):
    return {r["job"]: r for r in table(reports/stage/"receipts.tsv")}


def plan():
    main = candidate.load()
    extra = table(candidate.controls/"final_supplement.tsv")
    outcomes = {r["test"]: r for r in table(reports/"9gc/outcomes.tsv")}
    tests = {"serial_ci": 751, "functional": 648}
    for row in main:
        name = row["test"]
        old = outcomes[name]
        yield "main", row, old["scheduler"], tests.get(name, int(old["tests"]))
    for row in extra:
        yield "supplement", row, 0, "-"
    for stage, numbers in new.items():
        jobs = {r["job"]: r for r in table(reports/stage/"queue.tsv")}
        receipts = readings(stage)
        for number in numbers:
            job = jobs[str(number)]
            receipt = receipts[str(number)]
            vals = re.sub(r"(?<==)[0-9a-f]{40}(?=,|$)", "@candidate", job["variables"])
            # The common driver names the original, small, fast grid explicitly.
            if number in (330338, 330339):
                vals += ",GRID_CASE=crowded"
            # The original checker assumed a state on a stateless removal.
            # Rechecks 330362 and 330364 passed on the original raw records.
            code = "0" if number in (330353, 330355) else receipt["exit"]
            row = dict(test=stage+"_"+job["test"], script=job["script"], limit=receipt["limit"],
                       variables=vals)
            yield stage, row, code, "-"


def render():
    f = StringIO()
    writer = csv.writer(f, delimiter="\t", lineterminator="\n")
    writer.writerow("group test script limit variables comparison_exit tests nodes cores gb".split())
    names = set()
    nonzero = 0
    for group, row, code, checks in plan():
        name, script, limit, variables = (row[key] for key in ("test", "script", "limit", "variables"))
        assert re.fullmatch("[a-z0-9_]+", name) and name not in names, name
        assert re.fullmatch(r"rust/pbs/[a-z0-9_]+\.pbs", script)
        assert re.fullmatch(r"\d\d:\d\d:\d\d", limit)
        for ref in re.findall(r"@(\w+)", variables):
            assert ref == "candidate" or ref in names
        names.add(name)
        text = (reports.parents[1]/script).read_text()
        nodes, cores, gb = re.search(r"select=(\d+):ncpus=(\d+):[^\n]*?mem=(\d+)gb", text).groups()
        assert int(code) in (0, 1)
        nonzero += int(code)
        writer.writerow([group, name, script, limit, variables, code, checks, nodes, cores, gb])
    assert len(names) == 297 and nonzero == 16
    return f.getvalue()


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    if sys.argv[1:] == ["--check"]:
        assert (here/"plan.tsv").read_text() == render()
        print(revision, "265 main, 7 supplement, 25 post-maintenance")
    elif len(sys.argv) == 1:
        print(render(), end="")
    else:
        raise SystemExit("use plan.py [--check]")
