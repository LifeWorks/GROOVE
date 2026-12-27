"""Check the frozen development solver using archived PBS evidence."""
from collections import Counter
import csv
from hashlib import sha256
from pathlib import Path
import re
from runpy import run_path
import sys

HERE = Path(__file__).resolve().parent
REVISION = "dcbc1e3f59550130d8e1c85190c8021e0f190085"
sys.path.insert(0, str(HERE.parents[1] / "tools"))
from extended_checks import results


def rows(path):
    with path.open() as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def inventory(path):
    parsed = list(results(path))
    data = dict(parsed)
    assert len(data) == len(parsed)
    doc = re.findall(r"^test (rust/src/lib.rs - .*) \.\.\. ok$", path.read_text(), re.M)
    assert len(doc) == 1
    data["doc", doc[0]] = "ok"
    return data


def audit_jobs():
    for line in (HERE / "logs.sha256").read_text().splitlines():
        digest, name = line.split("  ", 1)
        assert sha256((HERE / name).read_bytes()).hexdigest() == digest, name
    requests = rows(HERE / "queue.tsv")
    receipts = {row["job"]: row for row in rows(HERE / "receipts.tsv")}
    decisions = rows(HERE / "scheduling/decisions.tsv")
    hosts = {row["job"]: row for row in rows(HERE / "scheduling/hosts.tsv")}
    ids = {row["test"]: row["job"] for row in requests}
    assert set(ids) == {"installation", "extended", "candidate", "planar_values",
                        "batch_cpu", "rsmpi", "domain_rotation"}
    assert len(ids) == len(requests) == len(receipts) == len(hosts) == 7
    revisions = set()
    for row in requests:
        job = row["job"]
        receipt = receipts[job]
        rev = dict(item.split("=", 1) for item in row["variables"].split(","))["REVISION"]
        revisions.add(rev)
        assert rev == REVISION
        assert row["test"] == receipt["test"] and receipt["queue"] == row["queue"]
        assert receipt["state"] == "F" and receipt["exit"] == "0"
        sample = [entry for entry in decisions if entry["job"] == job]
        assert len(sample) == 5 and {entry["queue"] for entry in sample} == {
            "maggard", "craven", "capybara", "kevlishvili", "zeke"}
        assert all(entry["selected"] == row["queue"] for entry in sample)
        log = (HERE / f"{job}.log.txt").read_text()
        assert hosts[job]["queue"] == row["queue"] and hosts[job]["host"] in log.splitlines()[:2]
        assert rev in log and log.endswith("exit=0\n") and "Traceback" not in log, job
    assert len(revisions) == 1
    print("All seven jobs exited zero on", next(iter(revisions)))
    return ids


def check_tests(ids):
    old = inventory(HERE.parent / "9aek/376462.tests.log.txt")
    assert Counter(old.values()) == Counter(ok=1054, ignored=63)
    path = HERE / (ids["installation"] + ".tests.log.txt")
    new = inventory(path)
    assert old.items() <= new.items()
    assert Counter(new.values()) == Counter(ok=1058, ignored=63)
    assert {name.split("::")[-1] for _, name in new.keys() - old.keys()} == {
        "continuing_catalyst_matches_separate_density_and_association",
        "monomer_drag_follows_template_changes_and_recomputes_each_center",
        "dense_and_sparse_keys_agree_on_duplicate_and_reordered_visits",
        "diagonal_cutoffs_match_the_full_distance_comparison",
    }
    assert set(new.values()) == {"ok", "ignored"}
    assert sum(map(int, re.findall(r"^test result: ok\. (\d+) passed", path.read_text(), re.M))) == \
        Counter(new.values())["ok"]
    pending = {key for key, status in new.items() if status == "ignored"}
    extended = HERE / (ids["extended"] + ".results.tsv")
    assert extended.read_bytes() == (HERE.parent / "9aea/376427.results.tsv").read_bytes()
    passed = list(results(HERE / (ids["extended"] + ".log.txt")))
    assert len(pending) == len(passed) == 63 and set(passed) == {(key, "ok") for key in pending}
    assert pending == {(row["target"], row["test"]) for row in rows(extended)}
    install = (HERE / (ids["installation"] + ".log.txt")).read_text()
    assert "Clean checkout, installed simulation, split restart and analysis passed" in install
    digests = re.findall(r"^(\w{64})  .*/(?:continuous|second)/restart.rsdat$", install, re.M)
    assert len(digests) == 2 and len(set(digests)) == 1
    print(len(new) - 63, "default tests and 63 extended tests passed")
    for target, name in sorted(new.keys() - old.keys()):
        print("Added", target, name)


def compatibility(ids):
    job = ids["candidate"]
    base = HERE.parent / "9adw"
    log = (HERE / f"{job}.log.txt").read_text()
    release = (base / "376267.log.txt").read_text()
    last = (HERE.parent / "9aek/376461.log.txt").read_text()
    pattern = r"^(?:BEGIN|END|PASS|MATCH|EQUILIBRIUM) .*"
    records = re.findall(pattern, log, re.M)
    assert len(records) == 367 and records == re.findall(pattern, last, re.M)
    panels = rows(HERE / f"{job}.candidate.tsv")
    assert len(panels) == 13
    assert [r["check"] for r in panels] == [r["check"] for r in rows(base / "376267.candidate.tsv")]
    for panel in panels:
        assert panel["exit"] == "0" and float(panel["seconds"]) > 0
        assert log.count("END " + panel["check"] + " exit 0\n") == 1
    for term in ("PASS 13 release checks", "MATCH all 14 files on four runners",
                 "MATCH serial and two-rank native split", "MATCH README native example",
                 "MATCH Rust gathered import and two-rank continuation restart.rsdat",
                 "PASS serial and distributed frames including empty snapshots",
                 "PASS rust initial points 900", "PASS rust final points 900",
                 "PASS rust six conserved site totals and three pair columns",
                 "PASS cpp births 36234", "PASS rust births 36234"):
        assert term in log, term
    for fmt, n in (("imports", 33), ("exchange", 17)):
        current = rows(HERE / f"{job}.{fmt}.tsv")
        assert len(current) == n and current == rows(base / f"376267.{fmt}.tsv")
        assert all(row["result"] == ("ok" if fmt == "imports" else "pass") for row in current)
    exchange = (HERE / f"{job}.exchange.tsv").read_bytes()
    assert exchange.count(b'\t""\n') == 17
    raw = exchange.replace(b'\t""\n', b'\t\n')
    assert sha256(raw).hexdigest() == (HERE / f"{job}.exchange.raw.sha256").read_text().split()[0]
    for pattern, n in [(r"^PASS \S+ exit [1-9]\d*$", 9), (r"^EQUILIBRIUM .*", 7)]:
        matches = sorted(re.findall(pattern, log, re.M))
        assert len(matches) == n and matches == sorted(re.findall(pattern, release, re.M))
    for line in re.findall(r"^EQUILIBRIUM .*", log, re.M):
        value = float(line.split("fraction ")[1].split()[0])
        target, tolerance = (1/6, .04) if "Y fraction" in line else (.25, .06)
        assert abs(value - target) <= tolerance
    serial = next(row.split()[0] for row in (HERE / f"{job}.binaries.sha256").read_text().splitlines()
                  if row.endswith("/nerdss-rs"))
    assert serial in (HERE / (ids["installation"] + ".log.txt")).read_text()
    assert serial + "  nerdss-rs\n" in (HERE / (ids["rsmpi"] + ".binaries.sha256")).read_text()
    print("13 groups, 33 imports, 17 exchanges and 9 expected rejections verified")


def numerical(ids):
    job = ids["planar_values"]
    num = (HERE / f"{job}.log.txt").read_text()
    grids = re.findall(r"table (\d+) \[(\d+), (\d+)\] max errors \[(\S+), (\S+)\]", num)
    assert [int(i) for i, *_ in grids] == list(range(9))
    assert sum(int(a) + int(b) for _, a, b, *_ in grids) == 2712
    assert max(float(x) for *_, a, b in grids for x in (a, b)) < 1e-6
    limits = re.findall(r"lipid (\d+) branch=(\d).*? raw_err=(\S+) p_err=(\S+) upper_err=(\S+) lower_err=(\S+)", num)
    assert [int(i) for i, *_ in limits] == list(range(14))
    assert Counter(r[1] for r in limits) == {"0": 2, "1": 11, "2": 1}
    assert [i for i, _, raw, *_ in limits if float(raw) > 1e-8] == ["6"]
    assert max(float(v) for _, _, _, *values in limits for v in values) < 1e-8
    off_errors = re.findall(r" off_err=(\S+) cost=", num)
    assert len(off_errors) == 14 and all(float(v) <= 1e-14 for v in off_errors)
    assert (HERE / f"{job}.release_precision.txt").read_bytes() == \
        (HERE.parent / "9adn/376237.release_precision.txt").read_bytes()
    print("2,712 planar values, 14 annular controls and independent precision data verified")


def parallel(ids):
    log = (HERE / (ids["batch_cpu"] + ".log.txt")).read_text()
    assert "point_backend_receives_only_free_slots_and_matches_serial_replay ... ok" in log
    assert "12 passed; 0 failed" in log
    optional = r"^test (spatial::\S+) \.\.\. ok$"
    previous = (HERE.parent / "9aek/376468.log.txt").read_text()
    prior = set(re.findall(optional, previous, re.M))
    assert len(prior) == 11
    assert set(re.findall(optional, log, re.M)) == prior | {
        "spatial::tests::diagonal_cutoffs_match_the_full_distance_comparison"}

    adapter = (HERE / (ids["rsmpi"] + ".log.txt")).read_text()
    assert "with ompi" in adapter and "test result: ok." in adapter
    for count in (1, 4):
        assert f"contract passed ranks={count} rounds=6 profiled_rounds=6" in adapter
    assert re.findall(r"^iteration 10, 5 particles, output .*/([^/\n]+)$", adapter, re.M) == [
        "serial", "nerdss-rs-rsmpi", "nerdss-rs-rsmpi-hybrid"]
    # The merged console in 376513 is incomplete (#637). Require the entire
    # replacement set, including all eight all-gather totals, from rank logs.
    assert len(re.findall(r"^collective_profile (\d+) allgather 26 \d+$", adapter, re.M)) == 5
    run_path(str(HERE.parent / "9aev/check.py"))["verify"]()
    job = ids["domain_rotation"]
    spin = (HERE / f"{job}.log.txt").read_text()
    control = HERE.parent / "9fb"
    assert (HERE / f"{job}.inputs.sha256").read_bytes() == (control / "inputs.sha256").read_bytes()
    expected = sha256((control / "metrics.tsv").read_bytes()).hexdigest()
    assert len((control / "metrics.tsv").read_bytes().splitlines()) == 8192
    assert re.findall(r"^([0-9a-f]{64})  .*/metrics-(\d+)\.tsv$", spin, re.M) == \
        [(expected, str(n)) for n in (1, 2, 4)]
    intervals = rows(HERE / f"{job}.intervals.tsv")
    assert len(intervals) == 17 and intervals == rows(control / "intervals.tsv")
    assert all(row["pass"] == "1" for row in intervals)
    print("Optional search, rsmpi and P11 across 1, 2 and 4 ranks passed")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Run without -O")
    jobs = audit_jobs()
    check_tests(jobs)
    compatibility(jobs)
    numerical(jobs)
    parallel(jobs)
