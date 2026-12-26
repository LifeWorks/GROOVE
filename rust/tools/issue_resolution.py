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


def github(rows, checked):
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
                 '{state labels(first:50){totalCount nodes{name}} comments(last:40){totalCount nodes{url body}}}'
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
            markers = [c for c in comments if f"<!-- groove-review-{n}-" in c["body"]]
            assert len(markers) == int(obs["resolution_markers"]), n
            note, = [c for c in comments if c["url"] == r["resolution_url"]]
            if r["resolution_stage"] in ("closed", "resolution-posted"):
                assert markers == [note], n
                if r["classification"] != "G":
                    assert "rust-rewrite" in note["body"] and "production release" in note["body"]
                    for commit in r["fix_commit"].split():
                        assert LINK+"/commit/"+commit in note["body"], n
    print(f"Reconciled {len(rows)} GitHub states and {len(ids)} sets of reviewed labels and comments")


def verify_resolution(record, readback):
    """Keep comment publication and issue closure as distinct GitHub events."""
    stage = record["resolution_stage"]
    status = record["current_status"]
    assert status == readback["state"]
    assert stage in ("closed", "resolution-posted", "review-note")
    assert (stage == "closed") == (status == "CLOSED")
    published = stage in ("closed", "resolution-posted")
    assert int(readback["resolution_markers"]) == int(published)
    if stage == "resolution-posted":
        assert status == "OPEN" and record["blocks_delivery"] == "yes"
        assert record["work_package"] != "-"
    if published:
        assert record["correction"] != "-"
        if record["classification"] != "G":
            assert record["fix_commit"] != "-" and record["pbs_jobs"] != "-"
            assert all(re.fullmatch("[0-9a-f]{40}", c) for c in record["fix_commit"].split())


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
        if s == "CLOSED":
            assert c in ("A","E","G") or (n == 101 and c == "F")
            assert r["blocks_delivery"] == "no"
        else:
            assert c != "A" and r["blocks_delivery"] in ("yes","no")
    counts = Counter((r["classification"],r["current_status"]) for r in rows.values())
    print("Class   total   closed   open")
    for c in LABELS:
        opened, closed = counts[c,"OPEN"], counts[c,"CLOSED"]
        print(f"{c:5s} {opened+closed:7d} {closed:8d} {opened:6d}")
    blockers = [n for n,r in rows.items() if r["current_status"] == "OPEN" and r["blocks_delivery"] == "yes"]
    print(f"{len(rows)} records, {sum(r['current_status']=='CLOSED' for r in rows.values())} closures, "
          f"{len(blockers)} open delivery gates", *blockers)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Assertions must be enabled")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--git", metavar="REF", help="verify evidence paths and commit reachability")
    parser.add_argument("--live", action="store_true", help="also read GitHub via gh without writing changes")
    args = parser.parse_args()
    issues = records(RUST / "ISSUE_RESOLUTION_AUDIT.tsv")
    snapshot = records(RUST / "reports/9abu/remote.tsv")
    validate(issues, snapshot)
    if args.git:
        git_evidence(issues, args.git)
    if args.live:
        github(issues, snapshot)
