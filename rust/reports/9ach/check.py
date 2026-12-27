"""Reconcile the archived CPU comparison without invoking either solver."""
from collections import Counter
import csv
from pathlib import Path
import re
from statistics import median

here = Path(__file__).resolve().parent


def rows(name):
    with (here / name).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def check():
    jobs = {r["job"]: r for r in rows("receipts.tsv")}
    assert len(jobs) == len(rows("queue.tsv")) == 9
    for entry in rows("queue.tsv"):
        job = entry["job"]
        receipt = jobs[job]
        assert receipt["queue"] == entry["queue"] and receipt["state"] == "F"
        assert receipt["exit"] == ("101" if job == "375882" else "0")
        suffix = ".txt" if job in ("375882", "375884", "375888") else ".log.txt"
        log = (here / (job + suffix)).read_text()
        assert log.strip().endswith("exit=" + receipt["exit"])
        assert entry["variables"].split(",")[0].split("=")[1] in log
        if job in ("375884", "375888"):
            totals = re.findall(r"test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored", log)
            assert tuple(sum(map(int, col)) for col in zip(*totals)) == (
                1018 if job == "375884" else 1020, 0, 59)
    original = (here.parent / "9abm/manifest.sha256").read_text().splitlines()
    assert [r for r in original if "  inputs/" in r] == (here / "inputs.sha256").read_text().splitlines()
    assert len(rows("profiles.tsv")) == 49
    for row in rows("profiles.tsv"):
        assert all(value == "1" for key, value in row.items() if key.startswith("equal_"))
    samples = rows("timings.tsv")
    assert len(samples) == 36 and all(r["cpu"] == r["exit"] == "0" for r in samples)
    summary = {(r["case"], r["engine"]): r for r in rows("summary.tsv")}
    files = Counter(row["case"] for row in rows("files.tsv"))
    assert files == dict(pair=12, free=12, rigid=13)
    assert len(rows("agreement.tsv")) == 12
    for row in rows("agreement.tsv"):
        assert int(row["rust_files_equal"]) == files[row["case"]]
        assert (int(row["equal_samples"]), int(row["samples"])) == {
            "free": (101, 101), "pair": (21, 21), "rigid": (2, 11)}[row["case"]]
    for case in files:
        medians = {}
        for engine in ("before", "cpp", "rust"):
            group = [r for r in samples if (r["case"], r["engine"]) == (case, engine)]
            assert sorted(int(r["repeat"]) for r in group) == [0, 1, 2, 3]
            assert sorted(int(r["order"]) for r in group if r["repeat"] != "0") == [0, 1, 2]
            times = sorted(int(r["wall_ns"]) / 1e9 for r in group if r["repeat"] != "0")
            row = summary[case, engine]
            assert times == [float(row[col]) for col in ("min_s", "median_s", "max_s")]
            medians[engine] = median(times)
        for engine in medians:
            for source in ("cpp", "before"):
                assert float(summary[case, engine][source+"_over_engine"]) == medians[source]/medians[engine]
        result = [r for r in samples if r["case"] == case and r["engine"] != "cpp"]
        for field in ("initial_sha256", "final_sha256", "rng4996_sha256"):
            assert len({r[field] for r in result}) == 1
    print("9 receipts, 36 launches, 37 release and 49 instrumented outputs reconciled")


if __name__ == "__main__":
    check()
