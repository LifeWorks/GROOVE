"""Compare both spellings to the original serial and distributed records."""
import csv
from hashlib import sha256
from pathlib import Path
import re

HERE = Path(__file__).resolve().parent


def read(name):
    with (HERE / name).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def compare(job, path, reference, keys, count):
    rows = read(path)
    assert len(rows) == len({tuple(r[k] for k in keys) for r in rows}) == count
    data = (HERE / path).read_bytes()
    assert data == (HERE / reference).read_bytes()
    print(job, path, count, sha256(data).hexdigest(), sep="\t")
    return rows


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    for path, jobs in (("", {"345624": 101, "345628": 0, "345636": 0, "345641": 0,
                            "345643": 101, "345644": 101}),
                       ("review/", {"345705": 0, "345718": 0, "345726": 0})):
        receipt = read(path + "receipts.tsv")
        assert len(receipt) == len(jobs)
        assert {r["job"]: int(r["exit"]) for r in receipt if r["state"] == "F"} == jobs
        for job, code in jobs.items():
            log = (HERE / path / (job + ".log.txt")).read_text()
            assert log.splitlines()[-1] == f"exit={code}"
            if code:
                assert "rate_only_conditions_share_the_product_across_partner_order_and_edits ... FAILED" in log
                assert "rust/tests/rigid_rates.rs:305:54" in log
            if path:
                passed = re.findall(r"^test result: ok\. (\d+) passed;", log, flags=re.M)
                assert sum(map(int, passed)) == {"345705": 20, "345718": 809, "345726": 699}[job]
    print("job", "table", "rows", "sha256", sep="\t")
    keys = "shape order reverse gate schedule seed".split()
    for job, name in ((345628, "short.tsv"), (345641, "full.tsv")):
        table = compare(job, name, "../9ja/conditional_release.tsv", keys, 144)
        assert all(r["cpp"] == "0" and r["counters"] == "11111"
                   and all(r[k] == "1" for k in "labels counts xyz rng native from_cpp to_cpp".split())
                   for r in table)
    compare(345636, "regions.tsv", "../9jb/conditional_domains.tsv", ("case", "run"), 120)
