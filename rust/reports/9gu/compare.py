"""Fix the planned controls before launch and report any changed outcomes by producer."""
from collections import Counter
import csv
from hashlib import sha256
from io import StringIO
from pathlib import Path
import re
import shutil
import sys

here = Path(__file__).resolve().parent
reports = here.parent
sys.path.insert(0, str(reports/"9ga"))
import candidate

# Keep the full timing tables in the original evidence. Only the cross-run
# comparison drops local elapsed times and node names, by explicit column name.
normalized = {
    ("continuation","results.tsv"): ("continuation.tsv", "seconds"),
    ("domain_scale","timings.tsv"): ("timings.tsv", "host step_ns communication_ns"),
    ("neighbors","idle.tsv"): ("idle.tsv", "pack_ns post_ns wait_ns unpack_ns"),
    ("shards","collectives.tsv"): ("collectives.tsv", "blocking_ns profiled_ns"),
    ("shards","exchange.tsv"): ("exchange.tsv", "pack_ns post_ns wait_ns unpack_ns communication_ns step_ns"),
    ("shards","traffic.tsv"): ("traffic.tsv", "communication_ns step_ns partition_ns"),
}

# This is a list of observed differences awaiting review, not a pass list.
open_comparisons = {
    "domain_planes": "208",
    "site_switch_surface_contacts_group": "181,183",
    "site_switch_surface_contacts_both": "181,183",
    "site_switch_surface_contacts_g4": "181,183",
    "site_switch_compartment_switch_distinct_pair_2_stock": "167",
    "site_switch_surface_prefix": "179",
    "site_switch_surface_cluster_plain": "185",
    "site_switch_surface_cycles_threshold": "194",
    "site_switch_surface_timeline": "179,194",
    "site_switch_surface_timeline_surface": "194",
    "site_switch_surface_timeline_center": "179",
    "site_switch_surface_rates": "179,194",
}


def lines(header, rows):
    output = StringIO()
    writer = csv.writer(output, delimiter="\t", lineterminator="\n")
    writer.writerow(header.split())
    writer.writerows(rows)
    return output.getvalue()


def digest(data):
    return sha256(data).hexdigest()


def comparable(root, key, checksum):
    if key not in normalized:
        return checksum
    name, skip = normalized[key]
    data = (root/name).read_bytes()
    assert digest(data) == checksum, name
    rows = list(csv.reader(StringIO(data.decode()), delimiter="\t"))
    fields = rows[0]
    assert len(fields)==len(set(fields)) and set(skip.split())<set(fields)
    keep = [i for i,x in enumerate(fields) if x not in skip.split()]
    assert all(len(row)==len(fields) for row in rows)
    return digest("".join("\t".join(row[i] for i in keep)+"\n" for row in rows).encode())


def keyed(root, name, fields):
    records = candidate.table(root/name)
    result = {tuple(row[k] for k in fields):row for row in records}
    assert len(records)==len(result), name
    return result


def expected():
    ref = reports/"9gb"
    plan = [r["test"] for r in candidate.load()]
    previous = keyed(ref, "outcomes.tsv", ["test"])
    controls = keyed(candidate.controls, "final.tsv", ["test"])
    tables = keyed(ref, "tables.tsv", ["test","file"])
    proposed = {k:(row["job"],row["lines"],row["sha256"]) for k,row in tables.items() if k[0] in plan}
    assert len(proposed)==349
    for (test,), row in controls.items():
        proposed[test,row["file"]] = row["job"], row["lines"], row["sha256"]
    plane = (reports/"9hq/plane-grid.tsv").read_bytes()
    assert len(plane.splitlines())==1057
    proposed["physics_controls","plane-grid.tsv"] = "318929","1057",digest(plane)
    assert len(proposed)==376 and set(normalized) < proposed.keys()
    specs = [(test,file,job,n,normalized.get((test,file),("","-"))[1].replace(" ",","),
              comparable(ref,(test,file),sha))
             for (test,file),(job,n,sha) in sorted(proposed.items())]
    counts = Counter(k[0] for k in proposed)
    jobs = []
    for test in plan:
        old = previous.get((test,))
        special = controls.get((test,))
        if special:
            job, status, checks = special["job"], special["exit"], "0"
        elif test in ("serial_ci", "functional", "physics_controls"):
            job, checks = {"serial_ci": ("318898","737"), "functional": ("318899","637"),
                           "physics_controls": ("318929","75")}[test]
            status = "0"
        else:
            job, status, checks = old["job"], old["scheduler"], old["tests"]
        assert status == ("1" if test in open_comparisons else "0"), test
        jobs.append((test,job,status,checks,counts[test],open_comparisons.get(test,"-")))
    assert len(open_comparisons)==12 and open_comparisons.keys()<set(plan)
    return {"jobs.tsv": lines("test reference_job exit tests tables issues",jobs),
            "tables.tsv": lines("test file reference_job lines omitted_columns comparison_sha256",specs)}


def compare(folder):
    required = keyed(here, "jobs.tsv", ["test"])
    actual = keyed(folder, "outcomes.tsv", ["test"])
    failures = []
    for k in sorted(required.keys() | actual.keys()):
        if k not in required or k not in actual:
            failures.append((k, "unexpected or missing job"))
            continue
        for before,after in (("exit","scheduler"),("exit","shell"),("tests","tests"),("tables","tables")):
            if required[k][before] != actual[k][after]:
                failures.append((k, after, required[k][before], actual[k][after]))
    controls = keyed(here, "tables.tsv", ["test","file"])
    current = keyed(folder, "tables.tsv", ["test","file"])
    for key in sorted(controls.keys() | current.keys()):
        if key not in controls or key not in current:
            failures.append((key, "unexpected or missing table"))
            continue
        trial = current[key]
        ref = controls[key]
        if trial["job"] != actual.get(key[:1], {}).get("job"):
            failures.append((key, "wrong producer"))
        if trial["lines"] != ref["lines"]:
            failures.append((key, "line count", ref["lines"], trial["lines"]))
        if comparable(folder,key,trial["sha256"]) != ref["comparison_sha256"]:
            failures.append((key, "changed output", ref["reference_job"], trial["job"]))
    for row in failures:
        print("Review", *row)
    print("Actual exits", dict(Counter(r["scheduler"] for r in actual.values())))
    if failures:
        raise SystemExit(f"{len(failures)} changes require review against the pre-launch controls")
    print("265 outcomes and test counts reproduced, including 12 original nonzero exits")
    print("370 tables match byte for byte, six match on all non-timing fields except host")


def check(write=False):
    for name, content in expected().items():
        if write:
            with (here/name).open("x") as out:
                out.write(content)
        assert (here/name).read_text()==content, name
    print("Controls fixed for 265 cases, 376 tables and 12 retained exceptions")


def check_producers():
    jobs = keyed(here, "jobs.tsv", ["test"])
    logs = keyed(here, "producers.tsv", ["test"])
    tables = keyed(here, "tables.tsv", ["test","file"])
    raw = keyed(here, "originals.tsv", ["test","file"])
    assert jobs.keys()==logs.keys() and tables.keys()==raw.keys()
    prior = keyed(reports/"9gb", "outcomes.tsv", ["test"])
    for key, required in jobs.items():
        log = logs[key]
        assert all(log[a]==required[b] for a,b in (("job","reference_job"), ("log_exit","exit"),
                                                   ("tests","tests"), ("tables","tables"))), key
        assert re.fullmatch("[a-f0-9]{64}", log["log_sha256"])
        if key in prior and prior[key]["job"] == log["job"]:
            assert prior[key]["log_sha256"] == log["log_sha256"], key
    for key, row in tables.items():
        assert row["reference_job"]==raw[key]["job"]==logs[key[:1]]["job"], key
        assert row["lines"]==raw[key]["lines"], key
        assert row["comparison_sha256"]==comparable(reports/"9gb",key,raw[key]["sha256"]), key
    print("All original producers and raw table digests agree with the proposed controls")


def original_jobs(root, dest):
    """Use PBS to check the proposed controls against the original result directories."""
    records = candidate.table(here/"jobs.tsv")
    assert len({r["reference_job"] for r in records})==265
    expected_tables = keyed(here, "tables.tsv", ["test","file"])
    sources = []
    actual = []
    tables = []
    for row in records:
        test, job = row["test"], row["reference_job"]
        folder = root/(job+".bcm11")
        data = (folder/"job.log").read_bytes()
        log = data.decode(errors="replace").splitlines()
        assert log[-1].startswith("exit="), job
        code = log[-1][5:]
        count = sum(int(r[1]) for line in log if (r:=re.match(r"test result: ok\. (\d+) passed",line)))
        files = sorted(folder.glob("*.tsv"))
        sources.append((test,job,code,count,len(files),digest(data)))
        actual.append((test,job,code,code,count,len(files)))
        for path in files:
            key = (test, path.name)
            if key in expected_tables:
                assert expected_tables[key]["reference_job"]==job, key
            if key in normalized:
                shutil.copyfile(path,dest/normalized[key][0])
            raw = path.read_bytes()
            tables.append((test,job,path.name,raw.count(b"\n")+int(bool(raw) and not raw.endswith(b"\n")),
                           digest(raw)))
    (dest/"producers.tsv").write_text(lines("test job log_exit tests tables log_sha256",sources))
    (dest/"outcomes.tsv").write_text(lines("test job scheduler shell tests tables",actual))
    (dest/"tables.tsv").write_text(lines("test job file lines sha256",tables))
    print("Pre-launch rehearsal with prior log exits, not new PBS receipts")
    compare(dest)


if __name__ == "__main__":
    sources = len(sys.argv)==4 and sys.argv[1]=="--sources"
    if not __debug__ or (not sources and sys.argv[1:] not in ([], ["--write"], ["9gc"])):
        raise SystemExit("use python3 -B compare.py [9gc]")
    check(sys.argv[1:]==["--write"])
    if sources:
        original_jobs(*map(Path, sys.argv[2:]))
    elif sys.argv[1:]!=["--write"]:
        check_producers()
        if sys.argv[1:]==["9gc"]:
            compare(reports/"9gc")
