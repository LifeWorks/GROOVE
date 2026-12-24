"""Check the frozen 9gc run list and the IDs of its within-round dependencies."""
from pathlib import Path
import csv
import re
import sys

controls = Path(__file__).resolve().parent/"controls"


def table(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def load():
    rows = table(controls/"final_plan.tsv")
    extra = table(controls/"final.tsv")
    names = {r["test"] for r in rows}
    assert len(rows) == len(names) == 265
    assert len(extra) == len({r["test"] for r in extra}) == 57
    assert [r["test"] for r in extra] == [r["test"] for r in rows[-57:]]
    assert all(r["exit"] == "0" and int(r["lines"]) > 1 for r in extra)
    assert sum(int(r["lines"])-1 for r in extra) == 9760
    seen = set()
    edges = 0
    for row in rows:
        assert re.fullmatch(r"rust/pbs/[\w.]+\.pbs", row["script"])
        assert re.fullmatch(r"\d\d:\d\d:\d\d", row["limit"])
        options = dict(field.split("=",1) for field in row["variables"].split(","))
        for key, value in options.items():
            if key in ("REVISION", "DRIVER"):
                assert value == "@candidate"
            elif value.startswith("@"):
                assert value[1:] in seen
                edges += 1
        if "REVISION" not in options:
            assert row["test"] in ("continuation", "downstream")
        seen.add(row["test"])
    assert edges == 14
    return rows


def verify(queue, receipts, rev, *, drivers=None):
    assert re.fullmatch("[0-9a-f]{40}", rev)
    runs = {r["test"]: r for r in queue}
    limits = {r["test"]: r["limit"] for r in receipts}
    assert len(queue) == len(runs) == len(limits) == len(receipts) == 265
    assert len({r["job"] for r in queue}) == len(queue)
    ids = {k: r["job"]+".bcm11" for k, r in runs.items()}
    ids["candidate"] = rev
    for planned in load():
        name = planned["test"]
        observed = runs[name]
        expected = re.sub(r"@(\w+)", lambda m: ids[m[1]], planned["variables"])
        if drivers and name in drivers:
            assert "DRIVER=" not in expected
            expected += ",DRIVER=" + drivers[name]
        assert observed["script"] == planned["script"], name
        assert observed["variables"] == expected, (name, expected, observed["variables"])
        assert limits[name] == planned["limit"], (name, limits[name], planned["limit"])


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 1:
        raise SystemExit("use python3 -B candidate.py")
    rows = load()
    for row in rows:
        assert (controls.parents[3]/row["script"]).is_file(), row["script"]
    print("265 jobs, 14 dependencies within the round, 57 reference tables with 9760 data rows")
