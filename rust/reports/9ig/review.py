"""Capture one pinned PBS round or repeat its comparisons from the archive."""
import argparse
from collections import Counter
import csv
from dataclasses import dataclass
from hashlib import sha256
from io import StringIO
from itertools import groupby
from pathlib import Path
import re
import sys
from typing import Callable
from zipfile import ZipFile

import plan

here = Path(__file__).resolve().parent
reports = here.parent
sys.path.insert(0, str(reports / "9gu"))
sys.path.insert(0, str(reports.parent / "tools"))
import candidate
import check_scheduling
import compare
import pack

baseline = reports / "9gc"
table = candidate.table
frozen = {r["test"]: r for r in table(here / "plan.tsv")}
revision = plan.revision
thread_tables = {
    ("threads", "timings.tsv"): ("threads/timings.tsv", "motion_s search_s"),
    ("threads", "results.tsv"): ("threads/results.tsv",
        "peak_kib motion_s motion_speedup motion_efficiency search_s search_speedup search_efficiency"),
    ("threads", "restarts.tsv"): ("threads/restarts.tsv", ""),
    ("thread_chain", "files.tsv"): ("chains/files.tsv", ""),
    ("thread_chain", "chain.tsv"): ("chains/chain.tsv", ""),
    ("hybrid", "results.tsv"): ("hybrid/restarts.tsv", ""),
    ("hybrid_nodes", "results.tsv"): ("hybrid/nodes.tsv", ""),
    ("hybrid_scale", "results.tsv"): ("hybrid/scale.tsv", "seconds"),
}
reactive_skip = "host communication_ns step_ns partition_ns pack_ns post_ns wait_ns unpack_ns"


def digest(data):
    return sha256(data).hexdigest()


def tsv(fields, records):
    return compare.lines(fields, records).encode()


def normalize(data, skip):
    if not skip:
        return digest(data)
    rows = list(csv.reader(StringIO(data.decode()), delimiter="\t"))
    columns = rows[0]
    assert len(columns) == len(set(columns)) and set(skip.split()) < set(columns)
    keep = [i for i, name in enumerate(columns) if name not in skip.split()]
    assert all(len(row) == len(columns) for row in rows)
    return digest("".join("\t".join(row[i] for i in keep) + "\n" for row in rows).encode())


def post_tables(name):
    stage, case = name.split("_", 1)
    shape = case.rsplit("_", 1)[-1]
    if stage in ("9ht", "9hw"):
        files = {case: case}
        if stage == "9hw":
            files["gates"] = "gates"
    elif stage == "9hv":
        files = {"partners": shape}
    elif stage in ("9hx", "9ia"):
        files = {"workers": shape}
    elif stage == "9hy":
        files = {"partner_add": case.replace("partners_", "narrow_")}
    elif stage == "9hz":
        files = {"added": case.removeprefix("events_")}
    elif stage == "9ib":
        files = {"planar_actions": case}
    elif stage == "9ic":
        files = {"catalytic": shape, "plane": shape + "_plane"}
    elif stage == "9ie":
        files = {"joint": "repaired"}
    elif stage == "9if":
        files = {"steps": "steps", "timings": "timings"}
    else:
        raise AssertionError(name)
    for raw, reference in files.items():
        yield raw + ".tsv", reports / stage / (reference + ".tsv"), reactive_skip if stage == "9if" else ""


def references():
    expected = {}
    for row in table(baseline / "tables.tsv"):
        key = row["test"], row["file"]
        assert key not in expected
        skip = compare.normalized.get(key, ("", ""))[1]
        expected[key] = compare.comparable(baseline, key, row["sha256"]), skip
    assert len(expected) == 376
    for key, (file, skip) in thread_tables.items():
        expected[key] = normalize((baseline / file).read_bytes(), skip), skip
    for name, row in frozen.items():
        if row["group"].startswith("9"):
            for file, reference, skip in post_tables(name):
                expected[name, file] = normalize(reference.read_bytes(), skip), skip
    return expected


@dataclass(frozen=True)
class Round:
    folder: Path
    revision: str
    render: Callable
    references: Callable

    def specs(self):
        path = self.folder / "plan.tsv"
        assert path.read_text() == self.render()
        records = table(path)
        specs = {r["test"]: r for r in records}
        assert len(records) == len(specs)
        return specs

    def corrections(self):
        """Driver-only fixes. Every exception needs a failed original launch."""
        path = self.folder / "driver_corrections.tsv"
        if not path.exists():
            return {}
        failed = {r["job"]: r for r in table(self.folder / "attempts/queue.tsv")}
        issues = {r["job"]: r["issue"] for r in table(self.folder / "attempts/issues.tsv")}
        result = {}
        for item in table(path):
            name = item["test"]
            jobs = item["original"].split(",")
            assert len(jobs) == len(set(jobs))
            witness = name
            if item["issue"] == "568":
                witness = "9lm_paired"
                assert name in {witness, "9oj_motion", "9ok_motion", "9os_motion", "9ot_motion"}
                specs = self.specs()
                assert specs[name]["script"] == specs[witness]["script"] == "rust/pbs/legacy_domains.pbs"
                assert specs[name]["tests"] == specs[witness]["tests"] == "9"
            if item["issue"] == "566" and name in {
                "domain_output_flat", "domain_output_combined", "domain_output_axial",
                "domain_output_axial_bulk", "domain_output_sphere"
            }:
                # The same Python assertion failed on the sparse fixture before
                # these five layouts launched. Require the exact common driver
                # and flags and allow only the layout selector to differ.
                witness = "domain_output_sparse"
                specs = self.specs()
                assert specs[name]["script"] == specs[witness]["script"] == "rust/pbs/domain_output.pbs"
                assert specs[name]["variables"] == specs[witness]["variables"] + ",POINTS=" + name[14:]
            for job in jobs:
                assert failed[job]["test"] == witness and issues[job] == item["issue"]
            # runs_in also checks every resolved argument, including the
            # parent job, against the same plan for all attempts.
            args = {failed[job]["variables"] for job in jobs}
            if item["issue"] == "570":
                assert name == "9sr_witness"
                assert self.specs()[name]["script"] == "rust/pbs/point_free_counts.pbs"
                assert args == {f"REVISION={self.revision},DRIVER={self.revision}"}
                assert re.fullmatch("[a-f0-9]{64}", item["python_sha256"])
            elif item["issue"] == "569":
                assert name == "gui_exchange_forms" and len(args) == 1
                assert re.fullmatch("REVISION=" + self.revision + r",SOURCE_JOB=[0-9]+\.bcm11,"
                                    r"REFERENCE_JOB=316507\.bcm11,EXTENDED=1,MODE=check", args.pop())
                assert re.fullmatch("[a-f0-9]{64}", item["python_sha256"])
            elif item["issue"] == "568":
                assert args == {"REVISION=" + self.revision}
                assert re.fullmatch("[a-f0-9]{64}", item["python_sha256"])
            elif item["issue"] in ("566", "567"):
                script = "domain_output" if item["issue"] == "566" else "gui_reactions"
                spec = self.specs()[witness]
                assert spec["script"] == f"rust/pbs/{script}.pbs"
                assert args == {spec["variables"].replace("@candidate", self.revision)}
                assert re.fullmatch("[a-f0-9]{64}", item["python_sha256"])
            elif item["issue"] == "401":
                suffix = {"9is_fixed_workers_retry": ",SCALE_RIGID=1", "9iu_correlated": ""}[name]
                assert args == {f"REVISION={self.revision},DRIVER={self.revision}" + suffix}
                assert re.fullmatch("[a-f0-9]{64}", item["python_sha256"])
            elif item["issue"] == "383":
                assert name == "9ko_review_trace" and len(args) == 1
                assert re.fullmatch("REVISION=" + self.revision + r",PARENT=[0-9]+\.bcm11", args.pop())
                assert re.fullmatch("[a-f0-9]{64}", item["python_sha256"])
            else:
                assert args == {"REVISION=" + self.revision}
            assert name not in result and re.fullmatch("[0-9a-f]{40}", item["driver"])
            assert re.fullmatch("[0-9a-f]{64}", item["sha256"])
            result[name] = item
        return result


original = Round(here, revision, plan.render, references)


def prior_launches(folder, archive=reports):
    """Resolve explicit earlier MPI failures without counting them as new attempts."""
    path = folder / "scheduling/prior.tsv"
    if not path.exists():
        return []
    failures = []
    seen = set()
    for request in table(path):
        stage, job = request["stage"], request["job"]
        assert re.fullmatch(r"9[a-z]{2}", stage) and job.isdigit() and job not in seen
        seen.add(job)
        source = archive / stage / "attempts"
        def lookup(name):
            record, = [r for r in table(source / name) if r["job"] == job]
            return record
        assert lookup("issues.tsv")["issue"] == "246"
        entry = lookup("queue.tsv")
        status = lookup("receipts.tsv")
        assert status["state"] == "F" and int(status["exit"]) != 0
        assert all(status[key] == entry[key] for key in ("test", "queue"))
        failures.append((int(job), entry["queue"], entry["script"]))
    return failures


def schedule(folder, runs, specs):
    rows = table(folder / "scheduling/decisions.tsv")
    assert len(rows) == 5 * len(runs)
    attempts = folder if folder.name == "attempts" else folder / "attempts"
    launches = {entry["job"] for entry in table(attempts / "issues.tsv")
                if entry["issue"] == "246"}
    failed = [(int(entry["job"]), entry["queue"], entry["script"])
              for entry in table(attempts / "queue.tsv") if entry["job"] in launches]
    earlier = prior_launches(attempts.parent)
    if earlier and runs:
        assert max(row[0] for row in earlier) < min(map(int, runs))
    failed.extend(earlier)
    seen = set()
    for job, group in groupby(rows, key=lambda row: row["job"]):
        assert job not in seen
        seen.add(job)
        records = list(group)
        actual = runs[job]
        assert len(records) == 5 and {r["queue"] for r in records} == check_scheduling.queues
        nodes = int(specs[actual["test"]]["nodes"])
        for r in records:
            assert r["test"] == actual["test"] and r["selected"] == actual["queue"]
            assert int(r["requested_nodes"]) == nodes
            if r["eligibility"] == "prior-start-failures":
                assert r["queue"] == "zeke" or (
                    nodes == 2 and r["queue"] == "maggard" and int(job) > 333315
                ) or (
                    nodes == 1 and r["queue"] in ("maggard", "capybara")
                    and any(prev < int(job) and queue == r["queue"] and script == actual["script"]
                            for prev, queue, script in failed)
                )
            else:
                eligible = int(r["eligible_nodes"]) >= nodes
                assert r["eligibility"] == ("resource-match" if eligible else "insufficient")
        choices = [r for r in records if r["eligibility"] == "resource-match"]
        winner, = [r for r in choices if r["queue"] == actual["queue"]]
        assert check_scheduling.order(winner) == min(map(check_scheduling.order, choices)), job
    assert seen == set(runs)


def runs_in(folder, ids, specs, partial=False, corrections=None):
    runs, receipts = table(folder / "queue.tsv"), table(folder / "receipts.tsv")
    assert len(runs) == len(receipts) == len({r["job"] for r in runs})
    schedule(folder, {r["job"]: r for r in runs}, specs)
    for run, receipt in zip(runs, receipts):
        assert all(run[k] == receipt[k] for k in ("job", "test", "queue"))
        name = run["test"]
        spec = specs[name]
        variables = re.sub(r"@(\w+)", lambda m: ids[m[1]], spec["variables"])
        fix = (corrections or {}).get(name)
        if fix and run["job"] not in fix["original"].split(","):
            if fix["issue"] in ("401", "570") or (fix["issue"] == "568" and name != "9lm_paired"):
                old = "DRIVER=" + ids["candidate"]
                assert variables.count(old) == 1
                variables = variables.replace(old, "DRIVER=" + fix["driver"])
            else:
                assert "DRIVER=" not in variables
                variables += ",DRIVER=" + fix["driver"]
        assert run["script"] == spec["script"] and run["variables"] == variables, name
        assert receipt["limit"] == spec["limit"], name
        if not partial or receipt["state"] == "F":
            assert receipt["state"] == "F" and receipt["ended"] != "-", name
            assert int(receipt["cores"]) == int(spec["nodes"]) * int(spec["cores"]), name
    return runs, receipts


def failed_launch(folder, status):
    """Verify the scheduler evidence when no job directory was created (#403)."""
    job = status["job"]
    assert status["state"] == "F" and status["exit"] == "-2"
    assert status["elapsed"] == "00:00:00" and not (folder/(job+".log.txt")).exists()
    header, *rows = (folder/(job+".pbs.txt")).read_text().splitlines()
    assert header == f"Job Id: {job}.bcm11"
    record = dict(row.split(" = ",1) for row in rows)
    assert len(record) == len(rows)
    expected = {"job_state": "F", "Exit_status": "-2", "queue": status["queue"],
                "resources_used.cput": "00:00:00", "resources_used.walltime": status["elapsed"],
                "resources_used.ncpus": status["cores"], "stime": status["started"],
                "obittime": status["ended"]}
    assert all(record.get(k) == v for k,v in expected.items())
    assert record["exec_host"] and record["comment"].endswith("failed")


def held_launch(folder, status, hosts):
    """Confirm a system hold and its termination without a solver start (#407)."""
    job = status["job"]
    assert status["state"] == "F" and status["exit"] == "-3" and status["elapsed"] == "-"
    assert not (folder/(job+".log.txt")).exists()
    placement, = (r for r in hosts if r["job"] == job)
    assert all(placement[k] == status[k] for k in ("queue","test"))
    assert placement["selection"].startswith("select=")
    selected = placement["selection"][7:]+":host="+placement["host"]
    comment = "job held, too many failed attempts to run"
    shared = {"Hold_Types":"s", "Exit_status":"-3", "queue":status["queue"],
              "Resource_List.ncpus":status["cores"], "Resource_List.walltime":status["limit"],
              "Resource_List.select":selected, "stime":status["started"], "obittime":status["ended"]}
    records = []
    for suffix,state,substate,reason in (("held","H","20",comment),
                                         ("after","F","91",comment+" and terminated")):
        header,*lines = (folder/f"{job}.{suffix}.txt").read_text().splitlines()
        assert header == f"Job Id: {job}.bcm11"
        data = dict(line.split(" = ",1) for line in lines)
        assert len(data) == len(lines)
        assert all(data.get(k) == v for k,v in shared.items())
        assert int(data["run_count"]) > 1 and data["Job_Owner"] and data["Job_Name"]
        assert not any(k.startswith("resources_used.") for k in data)
        assert data.pop("job_state") == state and data.pop("substate") == substate
        assert data.pop("comment") == reason
        records.append(data)
    assert records[0] == records[1]


def inputs(partial, campaign=original):
    here, revision = campaign.folder, campaign.revision
    specs = campaign.specs()
    queue = table(here / "queue.tsv")
    ids = {r["test"]: r["job"] + ".bcm11" for r in queue}
    assert len(ids) == len(queue) and set(ids) <= set(specs)
    if not partial:
        assert set(ids) == set(specs)
    ids["candidate"] = revision
    fixes = campaign.corrections()
    runs, receipts = runs_in(here, ids, specs, partial, fixes)
    if not partial:
        main = lambda rows: [r for r in rows if specs[r["test"]]["group"] == "main"]
        candidate.verify(main(runs), main(receipts), revision,
                         drivers={name: item["driver"] for name, item in fixes.items()})
    attempts = here / "attempts"
    failed, statuses = runs_in(attempts, ids, specs, corrections=fixes)
    causes = {r["job"]: r["issue"] for r in table(attempts / "issues.tsv")}
    assert set(causes) == {r["job"] for r in failed}
    assert not set(causes).intersection(r["job"] for r in runs)
    for r, status in zip(failed, statuses):
        job = r["job"]
        log = attempts / (job + ".log.txt")
        if causes[job] == "407":
            held_launch(attempts, status, table(here/"scheduling/hosts.tsv"))
            continue
        if causes[job] == "403":
            failed_launch(attempts, status)
            continue
        if causes[job] == "248":
            assert not log.exists()
            continue
        text = log.read_text(errors="replace")
        assert text and status["exit"] != "0"
        if causes[job] == "246":
            launcher = attempts / (job + ".launcher.log.txt")
            if launcher.exists():
                text += launcher.read_text(errors="replace")
            assert "exiting improperly" in text or "MPI_ABORT" in text
        elif causes[job] == "263":
            assert r["test"] == "domain_scale" and "n100" in text
        elif causes[job] == "570":
            fix = fixes[r["test"]]
            assert job in fix["original"].split(",") and fix["issue"] == "570"
            assert r["test"] == "9sr_witness" and status["exit"] == "1"
            assert "point_free_counts.py" in text and "== old[key], key" in text
            assert text.splitlines()[-2:] == ["AssertionError: ('box-oneway-1', 1)", "exit=1"]
        elif causes[job] in ("568", "569"):
            fix = fixes[r["test"]]
            assert job in fix["original"].split(",") and fix["issue"] == causes[job]
            if causes[job] == "568":
                assert r["test"] == "9lm_paired" and status["exit"] == "101"
                for item in ("flat_free/states-5.txt", "labeled_pair/bound.txt"):
                    assert f"couldn't read `rust/tests/fixtures/{item}`" in text
                assert text.splitlines()[-1] == "exit=101"
            else:
                assert r["test"] == "gui_exchange_forms" and status["exit"] == "1"
                assert "gui_exchange.py" in text and "in native_delta" in text
                assert "assert len(a) == len(b)" in text and text.splitlines()[-2:] == ["AssertionError", "exit=1"]
        elif causes[job] in ("566", "567"):
            fix = fixes[r["test"]]
            assert job in fix["original"].split(",") and fix["issue"] == causes[job]
            assert status["exit"] == "1" and text.splitlines()[-1] == "exit=1"
            if causes[job] == "566":
                condition = ("assert set(folder.glob('restart-*'))" if "SNAPSHOTS=1" in r["variables"]
                             else "assert len(files) == 2*n+checkpoints*(n+1)+len(tables)")
                assert "domain_output.py" in text and condition in text and "AssertionError" in text
            else:
                assert "gui_reactions.py" in text and "AssertionError: ('sink'," in text
                assert "[0, 'same', 'repeat', 'different', 'repeat', 'same']" in text
        elif causes[job] == "401":
            script = {"9is_fixed_workers_retry": "9is/check.py", "9iu_correlated": "rigid_balance.py"}[r["test"]]
            assert job in fixes[r["test"]]["original"].split(",") and status["exit"] == "1"
            assert script in text and "AssertionError:" in text and "exit=1" == text.splitlines()[-1]
            assert "'broadcast':" in text and "'allgather':" in text
        elif causes[job] == "383":
            assert r["test"] == "9ko_review_trace" and status["exit"] == "1"
            assert job in fixes[r["test"]]["original"].split(",")
            assert "wall_trace.py" in text and "AssertionError:" in text
            assert "self.sites.rejected[3] += 1;" in text and "exit=1" == text.splitlines()[-1]
        elif causes[job] == "277":
            assert r["test"] == "space" and status["exit"] == "101"
            assert "couldn't find file `rust/tests/common/assembly_domains.rs`" in text
            assert fixes["space"]["original"] == job
        elif causes[job] in ("265", "266", "267"):
            script = {"265": "dynamic_observations", "266": "mixed_observations",
                      "267": "legacy_xyz"}[causes[job]]
            assert r["script"] == f"rust/pbs/{script}.pbs"
            assert status["exit"] == "-29" and text.rstrip().endswith("exit=0")
        else:
            assert causes[job] == "247"
    return runs, receipts


def outcome(run, receipt, log, manifest, files, revision):
    lines = log.decode(errors="replace").splitlines()
    assert any(revision in s for s in lines[:30]), run["test"]
    code = lines[-1][5:] if lines[-1].startswith("exit=") else "-"
    tests = sum(int(m[1]) for s in lines if (m := re.match(r"test result: ok\. (\d+) passed", s)))
    return [run["job"], run["test"], receipt["exit"], code, tests, len(files),
            digest(log), digest(manifest) if manifest is not None else "-"]


def expanded_edits(log, planned, observed):
    """#264. Keep the frozen count of four and verify all five exact test names."""
    prefix = "distributed::local::"
    names = [
        "decisions::contests::tests::earliest_hit_wins_across_worker_partitions",
        "decisions::tests::batched_fresh_and_weighted_probabilities_reject_misrouting",
        "decisions::tests::competing_candidates_preserve_selection_and_releases",
        "population::tests::rotating_edits_preserve_native_stream_and_survivor_order",
        "population::tests::rotating_deletions_preserve_the_live_bond_and_next_visit_order",
    ]
    actual = re.findall(r"^test (\S+) \.\.\. ok$", log.decode(), re.M)
    return (planned in ("4", "5") and observed == 5 and
            sorted(actual) == sorted(prefix + name for name in names))


def interval_verdict(row):
    """Keep the numeric and named P11 decisions in one ledger."""
    values = []
    if "pass" in row:
        values.append(row["pass"])
    if "decision" in row:
        values.append({"pass": "1", "fail": "0"}.get(row["decision"], "-"))
    if not values or len(set(values)) != 1 or values[0] not in ("0", "1"):
        return "-"
    return values[0]


def inspect(runs, receipts, retrieve, inventory, partial=False, campaign=original):
    results = []
    indices = []
    compared = []
    decisions = []
    intervals = []
    specs = campaign.specs()
    expected = campaign.references()
    fixes = campaign.corrections()
    for run, receipt in zip(runs, receipts):
        if partial and receipt["state"] != "F":
            continue
        job, name = run["job"], run["test"]
        spec = specs[name]
        names = set(inventory(job))
        assert "job.log" in names, (job, name)
        log = retrieve(job, "job.log")
        manifest = retrieve(job, "manifest.sha256") if "manifest.sha256" in names else None
        files = sorted(f for f in names if f.endswith(".tsv"))
        if name in fixes:
            fix = fixes[name]
            assert ("Driver " + fix["driver"]).encode() in log.splitlines()[:5]
            prefix = "source/" if fix["issue"] == "569" else "./"
            line = fix["sha256"] + "  " + prefix + run["script"]
            assert line.encode() in manifest.splitlines(), (job, name, "driver digest")
            if fix["issue"] == "568":
                required = {
                    "rust/reports/9lm/check.py": fix["python_sha256"],
                    "rust/tests/fixtures/flat_free/states-5.txt":
                        "3748bcae29993229994846982f3bc735e647c190d374069eee3e57e5c72b37c8",
                    "rust/tests/fixtures/labeled_pair/bound.txt":
                        "cbea95af4cfbefca24de4acaa3b2293b85f9182dcd02203eb8ed5f058ea284f4",
                }
                for path, sha in required.items():
                    assert f"{sha}  ./{path}".encode() in manifest.splitlines(), (job, name, path)
            if fix["issue"] in ("566", "567", "569", "570"):
                script = Path(run["script"]).with_suffix(".py")
                line = fix["python_sha256"] + "  " + prefix + str(script)
                assert line.encode() in manifest.splitlines(), (job, name, "observer digest")
            if fix["issue"] == "401":
                observer = {"9is_fixed_workers_retry": "reports/9is/check.py",
                            "9iu_correlated": "pbs/rigid_balance.py"}[name]
                line = fix["python_sha256"] + "  ./rust/" + observer
                assert line.encode() in manifest.splitlines(), (job, name, "observer digest")
            if fix["issue"] == "383":
                line = fix["python_sha256"] + "  ./rust/pbs/wall_trace.py"
                assert line.encode() in manifest.splitlines(), (job, name, "observer digest")
        row = outcome(run, receipt, log, manifest, files, campaign.revision)
        results.append(row)
        wanted = {f for test, f in expected if test == name}
        reasons = []
        if row[2] != row[3]:
            reasons.append("receipt")
        if row[2] != spec["comparison_exit"]:
            reasons.append("exit")
        reviewed = "-"
        if name == "edits" and expanded_edits(log, spec["tests"], row[4]):
            if spec["tests"] == "4":
                reviewed = "#264"
        elif name == "edits" or (spec["tests"] != "-" and row[4] != int(spec["tests"])):
            reasons.append("tests")
        if wanted != set(files):
            reasons.append("inventory")
        for file in sorted(set(files) | wanted):
            key = name, file
            prior, skip = expected.get(key, ("-", ""))
            observed = "-"
            if file in names:
                data = retrieve(job, file)
                indices.append([job, name, file, len(data), data.count(b"\n") +
                                int(bool(data) and not data.endswith(b"\n")), digest(data)])
                observed = normalize(data, skip)
                if file.startswith("interval") and data:
                    items = list(csv.DictReader(StringIO(data.decode()), delimiter="\t"))
                    verdicts = Counter(interval_verdict(r) for r in items)
                    intervals.append([job, name, file, len(items), verdicts["1"],
                                      verdicts["0"], verdicts["-"]])
            different = observed != prior
            if different:
                reasons.append(file)
            compared.append([job, name, file, prior, observed, int(not different), skip or "-"])
        if reasons:
            print("Review", job, name, reasons, "tests", row[4], spec["tests"], flush=True)
        decisions.append([job, name, spec["group"], spec["comparison_exit"], row[2], row[3],
                          spec["tests"], row[4], len(files), reviewed, ",".join(reasons) or "-"])
    print(len(decisions), "finished,", len(indices), "tables,", sum(r[-1] != "-" for r in decisions),
          "changed outcomes,", sum(r[4] != "0" for r in decisions), "nonzero receipts")
    return {
        "outcomes.tsv": tsv("job test scheduler shell tests tables log_sha256 manifest_sha256", results),
        "tables.tsv": tsv("job test file bytes lines sha256", indices),
        "comparison.tsv": tsv("job test file expected observed match dropped", compared),
        "decisions.tsv": tsv("job test group expected scheduler shell planned_tests tests tables reviewed changes", decisions),
        "statistics.tsv": tsv("job test file rows pass fail other", intervals),
    }


def capture(root, partial, campaign=original):
    here = campaign.folder
    runs, receipts = inputs(partial, campaign)

    def path(job):
        return root / (job + ".bcm11")

    def inventory(job):
        return [p.name for p in path(job).iterdir()
                if p.name in ("job.log", "manifest.sha256") or p.name.endswith(".tsv")]

    output = inspect(runs, receipts, lambda j, f: (path(j) / f).read_bytes(), inventory, partial, campaign)
    for name, data in output.items():
        (here / name).write_bytes(data)
    if not partial:
        pack.build(here, root, here / "raw.zip")


def replay(campaign=original, *, defer_verdict=False):
    here = campaign.folder
    runs, receipts = inputs(False, campaign)
    archive = here / "raw.zip"
    pack.check(here, archive)
    entries = {}
    for (job, _test, file), key in pack.index(here).items():
        entries.setdefault(job, {})[file] = key
    with ZipFile(archive) as z:
        output = inspect(runs, receipts, lambda j, f: z.read("data/" + entries[j][f]),
                         lambda j: list(entries[j]), campaign=campaign)
    for name, data in output.items():
        assert (here / name).read_bytes() == data, name
    changed = [r["test"] for r in table(here / "decisions.tsv") if r["changes"] != "-"]
    if changed and not defer_verdict:
        raise SystemExit(f"Review changed results: {changed}")
    return changed


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    p = argparse.ArgumentParser()
    p.add_argument("--capture", type=Path, help="PBS output root, on compute node")
    p.add_argument("--partial", action="store_true")
    p.add_argument("--ledger", action="store_true")
    args = p.parse_args()
    if args.ledger:
        print(len(inputs(args.partial)[0]), "jobs verified")
    elif args.capture:
        capture(args.capture, args.partial)
        if not args.partial:
            replay()
    elif args.partial:
        p.error("--partial requires --capture or --ledger")
    else:
        replay()
