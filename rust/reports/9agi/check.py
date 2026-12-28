"""Check the frozen development solver using archived PBS evidence."""
from collections import Counter
import csv
from hashlib import sha256
from pathlib import Path
import re
import sys

HERE = Path(__file__).resolve().parent
REVISION = "2d0def1663029a685d517b34128f9b92e81082f1"
sys.path.insert(0, str(HERE.parents[1] / "tools"))
from extended_checks import results
from rsmpi_profiles import table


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
    actual = {r["job"]: r for r in rows(HERE / "scheduling/allocations.tsv")}
    ids = {row["test"]: row["job"] for row in requests}
    assert set(ids) == {"installation", "extended", "candidate", "planar_values",
                        "batch_cpu", "rsmpi", "domain_rotation"}
    assert len(ids) == len(requests) == len(receipts) == len(actual) == 7
    assert set(hosts) == set(actual) - {ids["batch_cpu"]}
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
        allocated = actual[job]
        host = allocated["exec_host"].split("/")[0]
        assert allocated["queue"] == row["queue"] and host in log.splitlines()[:2]
        if job in hosts:
            choice = hosts[job]
            assert choice["queue"] == row["queue"] and choice["host"] == host
            assert "select=" + allocated["request"] == choice["selection"] + ":host=" + host
        else:
            assert host == "gpu015" and row["queue"] == "zeke"
            assert allocated["request"] == "1:ncpus=4:mem=10gb"
        assert rev in log and log.endswith("exit=0\n") and "Traceback" not in log, job
    assert len(revisions) == 1
    print("All seven jobs exited zero on", next(iter(revisions)))
    return ids


def check_tests(ids):
    old = inventory(HERE.parent / "9afi/376863.tests.log.txt")
    assert Counter(old.values()) == Counter(ok=1067, ignored=63)
    path = HERE / (ids["installation"] + ".tests.log.txt")
    new = inventory(path)
    assert old.items() <= new.items()
    assert Counter(new.values()) == Counter(ok=1075, ignored=63)
    assert {name.split("::")[-1] for _, name in new.keys() - old.keys()} == {
        "encounter_export_keeps_endpoint_order_across_replacements_and_deletions",
        "row_lookup_matches_map_across_filter_replacement_and_fallback",
        "free_pose_draws_match_each_serial_rejection_and_stop_position",
        "paired_draws_match_the_original_stream_and_checkpoint_state",
        "cleared_draws_cross_refills_without_changing_the_next_choice",
        "combined_neighbor_and_stable_index_sort_matches_tuple_order",
        "compact_axis_intersections_match_the_ordered_cell_scan",
        "inactive_free_sites_are_filtered_before_any_draw",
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
    last = (HERE.parent / "9afi/376862.log.txt").read_text()
    pattern = r"^(?:BEGIN|END|PASS|MATCH|EQUILIBRIUM) .*"
    records = re.findall(pattern, log, re.M)
    prior = re.findall(pattern, last, re.M)
    assert len(records) == len(prior) == 367
    # facilitated.py submits the two rate runs to independent workers.
    # Compare their complete lines by label and pin their observed order
    # in both logs. Every other line must remain at its original position.
    pair = next(i for i, line in enumerate(prior) if line.startswith("EQUILIBRIUM cpp_rates "))
    assert prior[pair + 1].startswith("EQUILIBRIUM rust_rates ")
    assert records[:pair] == prior[:pair] and records[pair + 2:] == prior[pair + 2:]
    assert records[pair] == prior[pair + 1] and records[pair + 1] == prior[pair]
    for report, earlier in [(last, "cpp_rates"), (log, "rust_rates")]:
        elapsed = {name: float(value) for name, value in re.findall(
            r"^(cpp_rates|rust_rates) elapsed ([\d.]+) ", report, re.M)}
        assert set(elapsed) == {"cpp_rates", "rust_rates"}
        assert min(elapsed, key=elapsed.get) == earlier
    print("All 367 records match, with the two concurrent rate summaries in reverse order")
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
    assert "16 passed; 0 failed" in log
    optional = r"^test (spatial::\S+) \.\.\. ok$"
    previous = (HERE.parent / "9afi/376868.log.txt").read_text()
    prior = set(re.findall(optional, previous, re.M))
    assert len(prior) == 15
    assert set(re.findall(optional, log, re.M)) == prior | {
        "spatial::tests::compact_axis_intersections_match_the_ordered_cell_scan"}

    adapter = (HERE / (ids["rsmpi"] + ".log.txt")).read_text()
    assert "with ompi" in adapter and "test result: ok." in adapter
    for count in (1, 4):
        assert f"contract passed ranks={count} rounds=6 profiled_rounds=6" in adapter
    assert re.findall(r"^iteration 10, 5 particles, output .*/([^/\n]+)$", adapter, re.M) == [
        "serial", "nerdss-rs-rsmpi", "nerdss-rs-rsmpi-hybrid"]
    # Check every rank directly, independently of merged console ordering (#637).
    manifest = (HERE / "profiles.sha256").read_text().splitlines()
    files = {x.relative_to(HERE).as_posix() for x in (HERE / "profiles").glob("*/*.stderr")}
    assert len(manifest) == len(files) == 8
    for line in manifest:
        digest, path = line.split("  ", 1)
        files.remove(path)
        assert sha256((HERE / path).read_bytes()).hexdigest() == digest
    collected = HERE / (ids["rsmpi"] + ".collectives.tsv")
    assert table(HERE / "profiles") == collected.read_text()
    profile = rows(collected)
    assert len(profile) == 40
    assert [r["calls"] for r in profile if r["family"] == "allgather"] == ["26"] * 8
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
