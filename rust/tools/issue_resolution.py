"""Read-only reconciliation of the issue ledger and the recorded GitHub review."""
import argparse
from collections import Counter
import csv
import json
from pathlib import Path
import re
import subprocess

RUST = Path(__file__).resolve().parents[1]
ROOT = RUST.parent
REPO = "LifeWorks/GROOVE"
LINK = f"https://github.com/{REPO}"
LEGACY_LABEL = "legacy-cpp"
LEGACY_SNAPSHOT = LINK + "/tree/legacy-cpp-final"
SHARED_INPUTS = {459, 529, 530}
LABELS = dict(zip("ABCDEFGH", (
    "verified", "pending verification", "rust bug", "cpp upstream",
    "validation", "enhancement", "duplicate", "needs evidence",
)))


def records(path):
    with path.open(encoding="utf-8") as stream:
        rows = list(csv.DictReader(stream, delimiter="\t"))
    table = {int(r["number"]): r for r in rows}
    assert len(table) == len(rows) and all(None not in r and all(r.values()) for r in rows)
    return table


def run(*args, data=None):
    return subprocess.run(args, cwd=ROOT, input=data, check=True,
                          stdout=subprocess.PIPE, text=True).stdout


def maintenance_snapshot(original, closures):
    """Apply the separately recorded maintenance decisions to the frozen audit."""
    current = dict(original)
    for n, event in closures.items():
        prior = original[n]
        assert n not in SHARED_INPUTS, n
        assert prior["state"] == "OPEN" and prior["classification"] == "D", n
        assert prior["metadata"] == "verified" and prior["resolution_markers"] == "0", n
        assert event["state"] == "CLOSED" and event["state_reason"] == "NOT_PLANNED", n
        assert event["maintenance_label"] == LEGACY_LABEL, n
        assert prior["checked_update"] <= event["closed_at"] <= event["checked_update"], n
        assert int(event["comments"]) == int(prior["comments"]) + 1, n
        url = event["maintenance_url"]
        assert url.startswith(f"{LINK}/issues/{n}#issuecomment-") and url != prior["comment_url"], n
        # Preserve the original audit label, review URL, marker count and prior history.
        current[n] = {**prior, **{k: event[k] for k in (
            "state", "state_reason", "closed_at", "checked_update", "comments",
            "maintenance_label", "maintenance_url",
        )}}
    return current


def subsequent_reviews(snapshot, updates):
    """Apply individually verified readbacks without rewriting earlier evidence."""
    current = dict(snapshot)
    for n, new in updates.items():
        assert new["metadata"] == "verified" and new["state"] in ("OPEN", "CLOSED"), n
        if n in snapshot:
            old = snapshot[n]
            assert old["state"] == "OPEN" and old["classification"] == new["classification"], n
            assert old["checked_update"] < new["checked_update"], n
            if old["metadata"] == "verified":
                assert int(new["comments"]) > int(old["comments"]), n
                assert new["original_comments"] == old["original_comments"], n
        current[n] = new
    return current


def verify_maintenance_note(n, row, obs, item, labels, comments):
    """A maintenance decision has its own marker, separate from a verified fix."""
    notes = [c for c in comments if "<!-- groove-legacy-cpp-" in c["body"]]
    if row["resolution_stage"] != "not-planned":
        assert not notes and item["stateReason"] != "NOT_PLANNED", n
        if n in SHARED_INPUTS:
            assert LEGACY_LABEL not in labels, n
        if row["resolution_stage"] == "closed":
            expected = "DUPLICATE" if row["classification"] == "G" else "COMPLETED"
            assert item["stateReason"] == expected, n
        return
    assert item["stateReason"] == obs["state_reason"] == "NOT_PLANNED", n
    assert item["closedAt"] == obs["closed_at"] and LEGACY_LABEL in labels, n
    assert len(notes) == 1 and notes[0]["url"] == obs["maintenance_url"], n
    body = notes[0]["body"]
    assert body.count("<!-- groove-legacy-cpp-") == 1, n
    assert f"<!-- groove-legacy-cpp-{n}-not-planned -->" in body, n
    assert "not planned" in body.lower() and LEGACY_SNAPSHOT in body, n
    assert row["resolution_url"] in body, n
    assert f'{LINK}/blob/{row["evidence_revision"]}/rust/{row["reports"].split()[0]}' in body, n


def git_evidence(rows, ref):
    # The original timeline can reference unrelated development branches.
    # Only the fixes and concrete evidence cited in the review are required.
    history = set(run("git", "rev-list", ref).splitlines())
    paths = set()
    for n,r in rows.items():
        if r["review_stage"] != "reviewed":
            continue
        rev = r["evidence_revision"]
        assert rev in history, (n, "missing evidence revision")
        for commit in r["fix_commit"].split():
            if commit != "-":
                assert commit in history, (n, "missing fix revision")
        if n in SHARED_INPUTS and r["resolution_stage"] == "closed":
            changed = set()
            for commit in r["fix_commit"].split():
                changed.update(run("git", "diff-tree", "-r", "--no-commit-id", "--name-only",
                                   commit, "--", "sample_inputs").splitlines())
            assert changed.intersection(p[3:] for p in r["source_paths"].split()
                                        if p.startswith("../sample_inputs/")), n
        for item in (r["reports"]+" "+r["source_paths"]).split():
            assert item != "-", (n, "empty source or evidence")
            path = item[3:] if item.startswith("../") else "rust/" + item
            assert ".." not in Path(path).parts
            paths.add(rev + ":" + path)
    queries = sorted(paths)
    result = run("git", "cat-file", "--batch-check=%(objecttype)", data="\n".join(queries)+"\n")
    values = result.splitlines()
    assert len(values) == len(queries)
    for query, value in zip(queries, values):
        assert value in ("tree", "blob"), query
    print(f"Checked {len(paths)} distinct source and evidence paths at their pinned revisions on {ref}")


def verify_fix_note(number, row, body, branch=None):
    """Match the recorded branch disclosure without changing historical reviews."""
    if branch is None:
        # The original rewrite notes predate the structured Branch field.
        assert "rust-rewrite" in body, number
    else:
        declared = re.findall(r"^- Branch: (.+)$", body, re.MULTILINE)
        assert declared == [branch], (number, declared, branch)
    assert "production release" in body, number
    for commit in row["fix_commit"].split():
        assert LINK+"/commit/"+commit in body, number


def github(rows, checked):
    branches = {n: r["branch"] for n, r in records(RUST / "reports/maintenance/branches.tsv").items()}
    assert branches.keys() <= rows.keys()
    # Fetch metadata first. This bound is deliberately larger than the
    # audited set, so a new issue cannot silently disappear at the limit.
    fresh = json.loads(run("gh", "issue", "list", "--repo", REPO, "--state", "all",
                           "--limit", str(len(rows)+100), "--json", "number,title,url,state,updatedAt"))
    index = {r["number"]: r for r in fresh}
    assert index.keys() == rows.keys(), "Issue inventory changed. Refresh the audit first."
    for n,r in rows.items():
        x = index[n]
        assert (x["title"], x["url"], x["state"], x["updatedAt"]) == (
            r["title"], r["url"], r["current_status"], checked[n]["checked_update"]), n
    ids = sorted(n for n,r in rows.items() if r["review_stage"] == "reviewed")
    for offset in range(0, len(ids), 18):
        batch = ids[offset:offset+18]
        parts = [f'i{n}:issue(number:{n})' +
                 '{state stateReason closedAt labels(first:50){totalCount nodes{name}} comments(last:40){totalCount nodes{url body}}}'
                 for n in batch]
        query = ('query Review {repository(owner:"LifeWorks",name:"GROOVE"){' +
                 ' '.join(parts) + '} rateLimit{remaining resetAt}}')
        result = json.loads(run("gh", "api", "graphql", "-f", "query="+query))
        assert not result.get("errors")
        quota = result["data"]["rateLimit"]
        if quota["remaining"] < 180:
            raise SystemExit("Pause for API quota until " + quota["resetAt"])
        for n in batch:
            r, obs = rows[n], checked[n]
            item = result["data"]["repository"]["i"+str(n)]
            labels = {l["name"] for l in item["labels"]["nodes"]}
            assert len(labels) == item["labels"]["totalCount"]
            assert {l for l in labels if l in {"audit: "+v for v in LABELS.values()}} == {obs["verified_label"]}, n
            assert set(r["initial_labels"].split("|")) - {"-"} <= labels, n
            assert item["state"] == r["current_status"], n
            comments = item["comments"]["nodes"]
            assert len(comments) == item["comments"]["totalCount"] == int(obs["comments"]), n
            verify_maintenance_note(n, r, obs, item, labels, comments)
            markers = [c for c in comments if f"<!-- groove-review-{n}-" in c["body"]]
            assert len(markers) == int(obs["resolution_markers"]), n
            note, = [c for c in comments if c["url"] == r["resolution_url"]]
            if r["resolution_stage"] in ("closed", "resolution-posted"):
                assert markers == [note], n
                if r["classification"] != "G":
                    verify_fix_note(n, r, note["body"], branches.get(n))
    print(f"Reconciled {len(rows)} GitHub states and {len(ids)} sets of reviewed labels and comments")


def verify_hosted_wheel(row, root=RUST):
    """Require independent native wheel evidence for a host unavailable on Kodiak."""
    assert row["classification"] == "E" and row["source_paths"] == "python/ci_wheel.py"
    n = row["number"]
    receipt = root / "reports/maintenance/hosted" / (n + ".json")
    assert n.isdecimal() and receipt.is_file(), n
    job = json.loads(receipt.read_bytes())
    assert job["status"] == "completed" and job["conclusion"] == "success" and job["runner_id"], n
    assert job["head_sha"] == row["fix_commit"] and str(job["run_id"]) in row["verification_evidence"], n
    assert job["html_url"] == f'{LINK}/actions/runs/{job["run_id"]}/job/{job["id"]}', n
    reports = {Path(name) for name in row["reports"].split()}
    assert all(not p.is_absolute() and ".." not in p.parts for p in reports), n
    builds = [p for p in reports if p.name == "build.json"]
    assert len(builds) == 1, n
    folder = builds[0].parent
    build = json.loads((root / builds[0]).read_bytes())
    host = build["host"]
    # The local Linux x86-64 wheel and other cluster work must retain PBS provenance.
    platforms = {"windows-2025": "windows-x86_64", "ubuntu-24.04-arm": "linux-arm64",
                 "macos-26": "darwin-arm64", "macos-26-intel": "darwin-x86_64"}
    assert build["label"] in platforms and platforms[build["label"]] == host, n
    assert build["revision"] == job["head_sha"] and build["run"] == str(job["run_id"]), n
    assert job["labels"] == [build["label"]] and job["name"] == f'wheel ({build["label"]})', n
    assert any(job["html_url"] in (root / p).read_text(encoding="utf-8")
               for p in reports if p.name == "README.md"), n
    sums = folder / "SHA256SUMS.txt"
    assert sums in reports, n
    digest, wheel = (root / sums).read_text(encoding="ascii").split()
    assert re.fullmatch("[0-9a-f]{64}", digest) and wheel.startswith("groove_nerdss-"), n
    interpreters = set()
    for path in reports:
        if path.parent == folder and path.match("python-*.json"):
            data = json.loads((root / path).read_bytes())
            assert path.name == f'python-{data["interpreter"]}.json', n
            assert data["passed"] is True and data["host"] == host and data["os"] == build["os"], n
            assert data["wheel"] == wheel and data["sha256"] == digest, n
            interpreters.add(data["interpreter"].rsplit(".", 1)[0])
    assert {"3.12", "3.15"} <= interpreters, n


def verify_resolution(record, readback):
    """Keep comment publication and issue closure as distinct GitHub events."""
    stage = record["resolution_stage"]
    status = record["current_status"]
    assert status == readback["state"]
    assert stage in ("closed", "not-planned", "resolution-posted", "review-note")
    assert (stage in ("closed", "not-planned")) == (status == "CLOSED")
    assert (stage == "not-planned") == (readback.get("state_reason") == "NOT_PLANNED")
    if stage == "not-planned":
        assert record["classification"] == "D" and record["blocks_delivery"] == "no"
        assert readback["maintenance_label"] == LEGACY_LABEL
        assert readback["maintenance_url"] != record["resolution_url"]
    published = stage in ("closed", "resolution-posted")
    assert int(readback["resolution_markers"]) == int(published)
    if stage == "resolution-posted":
        assert status == "OPEN" and record["blocks_delivery"] == "yes"
        assert record["work_package"] != "-"
    if published:
        assert record["correction"] != "-"
        if record["classification"] != "G":
            assert record["fix_commit"] != "-"
            if record["pbs_jobs"] == "-":
                verify_hosted_wheel(record)
            assert all(re.fullmatch("[0-9a-f]{40}", c) for c in record["fix_commit"].split())


def verify_portable_evaluation(row):
    """#98 completed an opt-in comparison. A default change was never part of it."""
    assert row["classification"] == "F"
    assert {"rsmpi/Cargo.toml", "rsmpi/src/lib.rs", "rsmpi/README.md"} <= set(row["source_paths"].split())
    assert {"reports/9aci/README.md", "reports/9aci/build.md", "reports/9aci/375902.summary.tsv",
            "reports/9aci/375905.summary.tsv", "reports/9aci/375905.events.tsv"} <= set(row["reports"].split())
    assert {"375894", "375895", "375902", "375905"} <= set(row["pbs_jobs"].split())


def verify_upstream_delivery(row, root=RUST):
    """Tie a completed feature to its own pinned implementation and passing jobs."""
    n = row["number"]
    assert row["classification"] == "F" and row["current_status"] == "CLOSED"
    assert row["resolution_stage"] == "closed" and row["blocks_delivery"] == "no"
    with (root / "UPSTREAM_TRACKING.tsv").open(encoding="utf-8") as stream:
        entries = [r for r in csv.DictReader(stream, delimiter="\t") if r["issue"] == n]
    assert len(entries) == 1 and entries[0]["status"] == "verified", n
    verify_registered_evidence(row, entries[0], root)


def verify_registered_evidence(row, entry, root=RUST):
    """Check the evidence pinned at closure, independently of later replays."""
    n = row["number"]
    assert entry["issue"] == n and entry["status"] == "verified", n
    assert entry["rust_revision"] in row["fix_commit"].split(), n
    assert re.fullmatch("[a-f0-9]{40}", entry["rust_revision"]), n
    paths = set(entry["rust_paths"].split())
    reports = set(entry["evidence"].split())
    jobs = set(entry["pbs"].split())
    assert paths and "-" not in paths and paths <= set(row["source_paths"].split()), n
    assert reports and "-" not in reports and reports <= set(row["reports"].split()), n
    assert jobs and jobs <= set(row["pbs_jobs"].split()) and all(j.isdecimal() for j in jobs), n
    passed = set()
    for path in reports:
        assert not Path(path).is_absolute() and ".." not in Path(path).parts
        assert (root / path).is_file(), (n, path)
        if path.endswith("/receipts.tsv"):
            with (root / path).open(encoding="utf-8") as stream:
                for receipt in csv.DictReader(stream, delimiter="\t"):
                    if receipt["state"] == "F" and receipt["exit"] == "0":
                        passed.add(receipt["job"])
    assert jobs <= passed, (n, jobs - passed)


def validate(rows, checked):
    assert rows.keys() == checked.keys()
    assert sum(r["added_during_audit"] == "no" for r in rows.values()) == 458
    for n, r in rows.items():
        c, s, proof = r["classification"], r["current_status"], checked[n]
        assert c in LABELS and s in ("OPEN","CLOSED") and r["original_status"] == "OPEN"
        assert r["url"] == LINK+"/issues/"+str(n)
        assert (c, s) == (proof["classification"], proof["state"]), n
        if r["review_stage"] == "reserved":
            assert proof["metadata"] == "reserved" and s == "OPEN"
            assert r["resolution_stage"] == "reserved"
            assert c == ("F" if n in (98,102) else "H")
            assert r["label_applied"] == "no" and r["resolution_url"] == "-"
            continue
        assert r["review_stage"] == "reviewed" and proof["metadata"] == "verified", n
        assert r["label_applied"] == "yes" and proof["verified_label"] == "audit: "+LABELS[c]
        assert proof["comment_url"] == r["resolution_url"] and r["resolution_url"].startswith(
            r["url"]+"#issuecomment-"), n
        assert proof["original_comments"] == r["comment_count"]
        assert int(proof["comments"]) > int(proof["original_comments"]), n
        assert proof["checked_update"] == r["checked_at"], n
        assert re.fullmatch("[0-9a-f]{40}",r["evidence_revision"])
        assert all(r[k] != "-" for k in ("component","root_cause","verification_evidence",
                                          "source_paths","reports","remaining_work")), n
        verify_resolution(r, proof)
        if r["resolution_stage"] == "not-planned":
            assert n not in SHARED_INPUTS and c == "D", n
            assert proof["maintenance_url"] in r["remaining_work"], n
        elif s == "CLOSED":
            if c == "D":
                # A shared input can be fixed for both engines independently of
                # the retired C++ implementation. Require an actual sample fix.
                assert n in SHARED_INPUTS and r["fix_commit"] != "-", n
                assert any(p.startswith("../sample_inputs/") for p in r["source_paths"].split()), n
            elif n == 98:
                verify_portable_evaluation(r)
            elif c == "F" and n != 101:
                verify_upstream_delivery(r)
            else:
                assert c in ("A","E","G") or (n == 101 and c == "F")
            assert r["blocks_delivery"] == "no"
        else:
            assert c != "A" and r["blocks_delivery"] in ("yes","no")
    counts = Counter((r["classification"], r["resolution_stage"]) for r in rows.values())
    print("Class   total   completed   not planned   open")
    for c in LABELS:
        total = sum(r["classification"] == c for r in rows.values())
        done, retired = counts[c, "closed"], counts[c, "not-planned"]
        print(f"{c:5s} {total:7d} {done:11d} {retired:13d} {total-done-retired:6d}")
    blockers = [n for n,r in rows.items() if r["current_status"] == "OPEN" and r["blocks_delivery"] == "yes"]
    done = sum(counts[c, "closed"] for c in LABELS)
    retired = sum(counts[c, "not-planned"] for c in LABELS)
    print(f"{len(rows)} records, {done+retired} closures ({done} completed, "
          f"{retired} not planned), {len(rows)-done-retired} open, "
          f"{len(blockers)} open delivery gates", *blockers)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Assertions must be enabled")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--git", metavar="REF", help="verify evidence paths and commit reachability")
    parser.add_argument("--live", action="store_true", help="also read GitHub via gh without writing changes")
    args = parser.parse_args()
    issues = records(RUST / "ISSUE_RESOLUTION_AUDIT.tsv")
    snapshot = maintenance_snapshot(records(RUST / "reports/9abu/remote.tsv"),
                                    records(RUST / "reports/legacy-cpp/closures.tsv"))
    snapshot = subsequent_reviews(snapshot, records(RUST / "reports/maintenance/remote.tsv"))
    validate(issues, snapshot)
    if args.git:
        git_evidence(issues, args.git)
    if args.live:
        github(issues, snapshot)
