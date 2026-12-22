"""Preserve each interrupted 9gc attempt and follow it to the next PBS run."""
import csv
from collections import Counter, defaultdict
from hashlib import sha256
from pathlib import Path
import re
import sys
from zipfile import ZipFile

here = Path(__file__).resolve().parent
root = here.parent
sys.path.insert(0, str(root.parent/"9ga"))
sys.path.insert(0, str(root.parents[1]/"tools"))
from check_scheduling import order, queues, read
from pack import put

candidate = "a83097922c79c07b24170c99dc6419d4c9f94691"


def indexed(rows):
    result = {r["job"]: r for r in rows}
    assert len(rows) == len(result) and result
    return result


def inputs(folder):
    def records(name):
        return read(folder/name)

    jobs = indexed(records("queue.tsv"))
    receipts = indexed(records("receipts.tsv"))
    decisions = defaultdict(list)
    for row in records("decisions.tsv"):
        decisions[row["job"]].append(row)
    assert jobs.keys() == receipts.keys() == decisions.keys()
    for job, run in jobs.items():
        assert re.fullmatch(r"\d+", job)
        ack, choices = receipts[job], decisions[job]
        assert all(run[k] == ack[k] for k in ("job", "test", "queue"))
        assert ack["state"] == "F" and ack["ended"] != "-"
        if folder.name == "absent":
            assert job == "319217" and ack["exit"] == "0"
        else:
            assert ack["exit"] != "0"
        assert candidate in run["variables"]
        assert len(choices) == 5 and {r["queue"] for r in choices} == queues
        for r in choices:
            assert r["selected"] == run["queue"] and r["test"] == run["test"]
            nodes = 2 if run["test"] in {"domain_scale", "hybrid_nodes"} else 1
            assert int(r["requested_nodes"]) == nodes
            if r["queue"] == "zeke":
                assert r["eligibility"] == "prior-start-failures"
            else:
                available = int(r["eligible_nodes"]) >= nodes
                assert r["eligibility"] == ("resource-match" if available else "insufficient")
        feasible = [r for r in choices if r["eligibility"] == "resource-match"]
        chosen, = [r for r in feasible if r["queue"] == run["queue"]]
        assert order(chosen) == min(map(order, feasible))
    return jobs, receipts


def reason(data, receipt):
    lines = data.decode(errors="replace").splitlines()
    code = receipt["exit"]
    assert lines[-1] == "exit=" + code, receipt["job"]
    if any("exiting improperly" in line for line in lines[-40:]):
        return "246"
    if code == "124" or any("TimeoutExpired:" in line or
                            ("Killed" in line and "timeout " in line)
                            for line in lines[-40:]):
        return "247"
    raise ValueError(f"Inspect job {receipt['job']} separately")


def capture(pbs, out, jobs):
    saved = set()
    with ZipFile(out/"raw.zip", "x") as archive, (out/"files.tsv").open("x") as index:
        writer = csv.writer(index, delimiter="\t", lineterminator="\n")
        writer.writerow(("job", "file", "bytes", "sha256"))
        for job in jobs:
            folder = pbs/(job+".bcm11")
            for path in sorted(folder.iterdir()):
                if (path.name not in {"job.log", "hardware", "allocation"} and
                        path.suffix not in {".tsv", ".sha256"}):
                    continue
                assert path.is_file()
                data = path.read_bytes()
                key = sha256(data).hexdigest()
                writer.writerow((job, path.name, len(data), key))
                if key not in saved:
                    put(archive, "data/"+key, data)
                    saved.add(key)


def archive_check(folder, jobs, receipts):
    files = read(folder/"files.tsv")
    keys, names, issues = set(), set(), {}
    with ZipFile(folder/"raw.zip") as archive:
        for row in files:
            job, name, key = row["job"], row["file"], row["sha256"]
            assert job in jobs and Path(name).name == name and (job, name) not in names
            names.add((job, name))
            data = archive.read("data/"+key)
            assert sha256(data).hexdigest() == key and int(row["bytes"]) == len(data)
            keys.add("data/"+key)
            if name == "job.log":
                issues[job] = reason(data, receipts[job])
        assert len(keys) == len(archive.namelist()) and keys == set(archive.namelist())
    assert issues.keys() == jobs.keys()
    print(len(jobs), "interruptions", dict(Counter(issues.values())),
          len(names), "files,", len(keys), "distinct contents")
    return issues


def link_retries(original, receipts, issues, folder=here):
    jobs, accounts = original.copy(), receipts.copy()
    for subdir in ("", "hybrid", "threads", "chains"):
        more = indexed(read(root/subdir/"queue.tsv"))
        proof = indexed(read(root/subdir/"receipts.tsv"))
        assert more.keys() == proof.keys() and jobs.keys().isdisjoint(more)
        jobs.update(more)
        accounts.update(proof)
    assert len(jobs) == len(original) + 272
    seen, repeated = set(), set()
    for record in read(folder/"replacements.tsv"):
        old, new = record["from_job"], record["to_job"]
        assert old in original and old not in seen and new not in repeated
        assert record["issue"] == issues[old] and int(new) > int(old)
        assert record["test"] == jobs[old]["test"]
        assert record["queue"] == jobs[new]["queue"]
        assert all(jobs[old][k] == jobs[new][k] for k in ("test", "script", "variables"))
        assert all(accounts[old][k] == accounts[new][k] for k in ("limit", "cores"))
        assert accounts[new]["state"] == "F" and accounts[new]["ended"] != "-"
        assert all(accounts[new][k] == jobs[new][k] for k in ("test", "queue", "job"))
        seen.add(old)
        repeated.add(new)
    assert seen == original.keys()
    print(folder.name, len(seen), "same-command replacements")


def missing_output():
    folder = root/"absent"
    jobs, proof = inputs(folder)
    assert list(jobs) == ["319217"]
    link_retries(jobs, proof, {"319217": "248"}, folder)
    first = (root/"archive/initial_collection.log.txt").read_text().splitlines()
    assert "FileNotFoundError" in first[-2] and "319217.bcm11/job.log" in first[-2]
    assert first[-1] == "exit=1"
    receipts = indexed(read(root/"archive/receipts.tsv"))
    assert receipts["319300"]["exit"] == "1" and receipts["319309"]["exit"] == "0"
    assert indexed(read(root/"receipts.tsv"))["319302"]["exit"] == "0"
    label = jobs["319217"]["test"]
    assert label == "site_switch_rigid_sequence_shared"
    result, = [r for r in read(root/"tables.tsv") if r["test"] == label]
    expected, = [r for r in read(root.parent/"9gu/tables.tsv") if r["test"] == label]
    assert result["file"] == expected["file"] == "rigid_sequence.tsv"
    assert result["job"] == "319302" and result["lines"] == expected["lines"] == "49"
    assert result["sha256"] == expected["comparison_sha256"]
    print("319217 lacks a log, 319302 provides the expected 48 data rows")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Run with Python assertions enabled")
    jobs, receipts = inputs(here)
    if len(sys.argv) == 4 and sys.argv[1] == "--capture":
        pbs, out = map(Path, sys.argv[2:])
        capture(pbs, out, jobs)
        archive_check(out, jobs, receipts)
    elif len(sys.argv) == 1:
        link_retries(jobs, receipts, archive_check(here, jobs, receipts))
        missing_output()
    else:
        raise SystemExit("Use check.py or check.py --capture PBS_ROOT NEW_OUTPUT")
