"""Preserve older controls used as inputs to the final overnight regression."""
import argparse
from collections import defaultdict
import csv
from hashlib import sha256
from io import StringIO
from pathlib import Path
import re
import sys
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

here = Path(__file__).resolve().parent
reports = here.parent
sys.path.insert(0, str(reports/"9ga"))
import candidate
import pack


def digest(data):
    return sha256(data).hexdigest()


def tsv(header, rows):
    stream = StringIO()
    writer = csv.writer(stream, delimiter="\t", lineterminator="\n")
    writer.writerow(header.split())
    writer.writerows(rows)
    return stream.getvalue()


def references():
    supplied = []
    for row in candidate.load():
        name = row["test"]
        options = dict(pair.split("=", 1) for pair in row["variables"].split(","))
        for key, value in options.items():
            if re.fullmatch(r"\d+\.bcm11", value):
                supplied.append((name, key, value.split(".")[0], "plan"))
        if row["script"] == "rust/pbs/contact_states.pbs":
            source = (reports.parents[1]/row["script"]).read_text()
            for key in ("SPHERE_BUILD", "SPHERE_MAIN"):
                assert key not in options
                job, = re.findall(r"\$\{"+key+r":-(\d+)\.bcm11\}", source)
                supplied.append((name, key, job, "default"))
    assert len({r[2] for r in supplied if r[3]=="plan"}) == 15
    assert {r[2] for r in supplied if r[3]=="default"} == {"311340", "311739"}
    assert len({r[:2] for r in supplied}) == len(supplied)
    return sorted(supplied)


def collect(root, archive, ids):
    # Only the producer logs, manifests and top-level result tables are archived.
    with ZipFile(archive, "x") as saved:
        for job in ids:
            folder = root/(job+".bcm11")
            files = [folder/"job.log"] + sorted(folder.glob("*.tsv"))
            manifest = folder/"manifest.sha256"
            if manifest.exists():
                files.append(manifest)
            for path in files:
                entry = ZipInfo(job+"/"+path.name)
                saved.writestr(entry, path.read_bytes(), compress_type=ZIP_DEFLATED)


def describe(archive, ids):
    inventory = []
    summaries = []
    used = defaultdict(set)
    with ZipFile(archive) as source:
        for path in sorted(source.namelist()):
            job, name = path.split("/")
            assert job in ids and name not in used[job]
            assert name in ("job.log", "manifest.sha256") or name.endswith(".tsv")
            used[job].add(name)
            data = source.read(path)
            inventory.append((job, name, len(data), digest(data)))
        assert set(used) == set(ids)
        for job in ids:
            lines = source.read(job+"/job.log").decode().splitlines()
            expected = "1" if job=="317661" else "0"
            assert lines[-1] == "exit="+expected, job
            versions = {}
            for line in lines[:12]:
                match = re.match(r"(?:(Testing|Driver) )?([a-f0-9]{40})(?: |$)", line)
                if match:
                    versions[match[1] or "head"] = match[2]
            version = versions.get("Testing") or versions["head"]
            summaries.append((job, version, versions.get("Driver", versions.get("head", "-")),
                              expected, len(used[job])))
    print(len(summaries), "historical jobs and", len(inventory), "files, retaining exit 1 for 317661")
    return {"files.tsv": tsv("job file bytes sha256", inventory),
            "sources.tsv": tsv("job tested_or_head driver_or_head log_exit files", summaries)}


def baseline(root, restore=None):
    """Reproduce each historical table from the equivalent byte stream already in Git."""
    legacy = {}
    for stem in ("jobs","supplement"):
        for row in pack.read(reports/"9cv"/(stem+".tsv")):
            assert row["test"] not in legacy
            legacy[row["test"]] = row["job"]
    assert len(legacy)==44
    stage = reports/"9gb"
    index = pack.index(stage)
    jobs = {r["test"]:r["job"] for r in pack.read(stage/"queue.tsv")}
    pairs = []
    for row in pack.read(stage/"baseline.tsv"):
        assert row["same"]=="1" and row["previous"]==row["current"]
        pairs.append((row["test"], row["file"], row["test"], row["previous"]))
    assert len(pairs) == len({(test, file) for test, file, *_ in pairs}) == 62
    for file, test, name in (("results.tsv","downstream","downstream.tsv"),
                             ("psf.tsv","history_compare_join","psf.tsv")):
        pairs.append(("downstream", file, test, digest((reports/"9cv"/name).read_bytes())))
    output = []
    if restore:
        restore.mkdir()
    with ZipFile(stage/"raw.zip") as raw:
        for before, file, after, expected in pairs:
            key = index[jobs[after], after, file]
            assert key == expected, (before, file)
            data = raw.read("data/"+key)
            assert digest(data) == key
            if root:
                assert (root/(legacy[before]+".bcm11")/file).read_bytes() == data
            if restore:
                folder = restore/(legacy[before]+".bcm11")
                folder.mkdir(exist_ok=True)
                with (folder/file).open("xb") as saved:
                    saved.write(data)
            output.append((legacy[before], before, file, jobs[after], after, len(data), key))
    print("9cv and 9gb share all 62 baseline tables plus downstream and PSF outputs")
    return tsv("original_job original_test file archived_job archived_test bytes sha256", output)


def check(dest, root):
    inputs = references()
    ids = sorted({r[2] for r in inputs})
    archive = dest/"historical.zip"
    if root:
        collect(root, archive, ids)
    tables = describe(archive, ids)
    tables["inputs.tsv"] = tsv("test parameter job source", inputs)
    tables["baseline.tsv"] = baseline(root)
    for name, text in tables.items():
        if root:
            (dest/name).write_text(text)
        assert (dest/name).read_text() == text, name
    names = sorted([*tables, archive.name])
    hashes = "".join(digest((dest/f).read_bytes())+"  "+f+"\n" for f in names)
    if root:
        (dest/"evidence.sha256").write_text(hashes)
    assert (dest/"evidence.sha256").read_text() == hashes
    print(len(inputs), "references from", len({r[0] for r in inputs}), "planned tests")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--capture", type=Path, help="read these original PBS results")
    parser.add_argument("--dest", type=Path, default=here)
    parser.add_argument("--show", nargs=2, metavar=("JOB", "FILE"))
    parser.add_argument("--restore-baseline", type=Path,
                        help="write the 64 original tables under a new scratch directory")
    args = parser.parse_args()
    if not __debug__:
        raise SystemExit("use python3 -B with assertions enabled")
    if args.restore_baseline:
        if args.capture or args.show:
            parser.error("restore requires only archived tables")
        assert baseline(None, args.restore_baseline) == (args.dest/"baseline.tsv").read_text()
    elif args.show:
        job, file = args.show
        row, = [r for r in pack.read(args.dest/"files.tsv") if r["job"]==job and r["file"]==file]
        with ZipFile(args.dest/"historical.zip") as source:
            data = source.read(job+"/"+file)
            assert digest(data)==row["sha256"]
            sys.stdout.buffer.write(data)
    else:
        check(args.dest, args.capture)
