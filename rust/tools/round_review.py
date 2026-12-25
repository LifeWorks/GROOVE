"""Freeze and audit subsequent common revisions against the December 24 archives."""
import argparse
import gzip
import json
from pathlib import Path
import re
import sys
import tempfile
from zipfile import ZipFile

import round_profiles

rust = Path(__file__).resolve().parents[1]
reports = rust/"reports"
baseline = reports/"9ig"
sys.path.insert(0, str(baseline))
import evidence
import replay
import review

table, tsv, pack = review.table, review.tsv, review.pack
fields = "group test script limit variables comparison_exit tests nodes cores gb"


def baseline_rows(name, expected):
    path = baseline/(name+".tsv")
    assert review.digest(path.read_bytes()) == expected
    return table(path)


def plan(config):
    prior = baseline_rows("plan", "007310f272fe205a55a99fc763a3f863f917e65136f02814c3d84fbe82a21b2b")
    totals = config["tests"]
    result, seen = [], set()

    def add(group, row, limit, code, tests):
        name, script, variables = (row[key] for key in ("test", "script", "variables"))
        assert re.fullmatch("[a-z0-9_]+", name) and name not in seen
        assert re.fullmatch(r"rust/pbs/[a-z0-9_]+\.pbs", script)
        assert re.fullmatch(r"\d\d:\d\d:\d\d", limit)
        assert all(ref == "candidate" or ref in seen for ref in re.findall(r"@(\w+)", variables))
        seen.add(name)
        body = (rust.parent/script).read_text()
        resources = re.search(r"select=(\d+):ncpus=(\d+):[^\n]*?mem=(\d+)gb", body).groups()
        result.append((group, name, script, limit, variables, code, tests, *resources))

    for row in prior:
        add(row["group"], row, row["limit"], row["comparison_exit"], totals.get(row["test"], row["tests"]))
    parents = dict(config.get("parents", {}))
    for stage, job, tests in config["add"]:
        # Preserve the named snapshot of an in-progress plane calculation.
        # A later review must not substitute the latest cache contents.
        assert re.fullmatch(
            r"9[a-z]{2}(/(review|order|bridge|active|check|replay|mpi|series|rates|audit))?"
            r"|9kp/archive|9jq/[a-z]+/review|9ls/ci|9ub/fixed|9ue/fixed", stage)
        folder = reports/stage
        r, = (r for r in table(folder/"receipts.tsv") if int(r["job"]) == job)
        row, = (r for r in table(folder/"queue.tsv") if int(r["job"]) == job)
        assert r["state"] == "F" and r["test"] == row["test"]
        row["test"] = stage.replace("/", "_")+"_"+row["test"]
        row["variables"] = re.sub(r"(?<==)[a-f0-9]{40}(?=,|$)", "@candidate", row["variables"])
        for old, parent in parents.pop(row["test"], {}).items():
            assert parent in seen and re.fullmatch(r"[0-9]+\.bcm11", old)
            variables, count = re.subn(r"(?<==)"+re.escape(old)+r"(?=,|$)", "@"+parent, row["variables"])
            assert count == 1
            row["variables"] = variables
        add(stage, row, r["limit"], r["exit"], totals.get(row["test"], tests))
    assert not parents
    assert set(totals) <= seen
    assert len(seen) == config["jobs"] and sum(int(row[5]) != 0 for row in result) == config["nonzero"]
    return tsv(fields, result).decode()


def original():
    rows = baseline_rows("comparison", "ad4dded8961dcfd33ab2e482d8265bc3279f4fdaa3f91f5e58d7152a1243e518")
    assert len(rows) == 414 and all(r["match"] == "1" for r in rows)
    return {(r["test"], r["file"]): (r["observed"], "" if r["dropped"] == "-" else r["dropped"])
            for r in rows}


def references(folder, config):
    expected, seen = original(), set()
    exclusions = round_profiles.exclusions(config)
    reviewed = {}
    if "replacements" in config:
        path = reports / "9sb/replacements.tsv"
        assert review.digest(path.read_bytes()) == config["replacements"]
        for row in table(path):
            reviewed[row["test"], row["file"]] = row
        assert len(reviewed) == 34
    names = {r["test"] for r in table(folder/"plan.tsv")}
    for row in table(folder/"references.tsv"):
        key = (row["test"], row["file"])
        assert key not in seen and key[0] in names
        seen.add(key)
        data = (reports/row["source"]).read_bytes()
        if row["source"].endswith(".gz"):
            data = gzip.decompress(data)
        # Placement and timing exclusions belong to the original comparison.
        # A reviewed replacement changes only the reference data.
        assert key not in exclusions or key not in expected
        skip = expected[key][1] if key in expected else exclusions.get(key, "")
        compared = review.normalize(data, skip)
        if key in reviewed:
            proof = reviewed.pop(key)
            assert proof["source"] == row["source"] and proof["dropped"] == (skip or "-")
            assert proof["raw"] == review.digest(data) and proof["expected"] == compared
        else:
            assert key not in expected or not skip
        expected[key] = compared, skip
    assert not reviewed
    assert set(exclusions) <= seen
    assert len(expected) == config["tables"]
    return expected


def ledger(folder):
    config = json.loads((folder/"config.json").read_text())
    assert re.fullmatch("[a-f0-9]{40}", config["revision"])
    return review.Round(folder, config["revision"], lambda: plan(config), lambda: references(folder, config))


def changes(campaign, verify):
    folder = campaign.folder
    old = original()
    labels = {(r["test"], r["file"]): r["source"] for r in table(folder/"references.tsv")}
    rows = []
    for r in table(folder/"comparison.tsv"):
        key = r["test"], r["file"]
        before = old.get(key, ("-", ""))[0]
        if key in labels or before != r["observed"]:
            rows.append([r["job"], *key, labels.get(key, "-"), before,
                         r["expected"], r["observed"], r["match"]])
    data = tsv("job test file source previous expected observed match", rows)
    path = folder/"updates.tsv"
    if verify:
        assert path.read_bytes() == data
    else:
        path.write_bytes(data)
    print(len(rows), "new or updated tables,", sum(r[4] not in ("-", r[6]) for r in rows),
          "different from 9ig")


def archive(folder, restore):
    """Store new payloads only. Rebuild the full archive before verifying it."""
    full, extra = folder/"raw.zip", folder/"delta.zip"
    with ZipFile(baseline/"raw.zip") as previous:
        keys = {p for p in previous.namelist() if p.startswith("data/")}
        if restore:
            items = list(pack.names) + ["data/"+key for key in sorted(set(pack.index(folder).values()))]
            with ZipFile(extra) as delta, ZipFile(full, "x") as out:
                assert len(delta.namelist()) == len(set(items)-keys)
                assert set(delta.namelist()) == set(items)-keys
                for name in items:
                    pack.put(out, name, (previous if name in keys else delta).read(name))
        else:
            with ZipFile(full) as src, ZipFile(extra, "x") as out:
                for name in src.namelist():
                    if name not in keys:
                        pack.put(out, name, src.read(name))
        print("Delta archive", extra.stat().st_size, "bytes")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("stage")
    action = parser.add_mutually_exclusive_group()
    action.add_argument("--plan", action="store_true")
    action.add_argument("--check", action="store_true")
    action.add_argument("--ledger", action="store_true")
    action.add_argument("--capture", type=Path)
    parser.add_argument("--partial", action="store_true")
    args = parser.parse_args()
    if not re.fullmatch("9[a-z]{2}", args.stage) or not __debug__:
        raise SystemExit("supply a report stage with assertions enabled")
    if args.partial and not (args.capture or args.ledger):
        parser.error("--partial requires --ledger or --capture")
    folder = reports/args.stage
    campaign = ledger(folder)
    if args.plan:
        print(campaign.render(), end="")
    elif args.check:
        print(campaign.revision, len(campaign.specs()), "planned jobs")
        # Older rounds remain reproducible without a candidate CI archive.
        inventory = json.loads((folder/"config.json").read_text()).get("test_inventory")
        if inventory is not None:
            import round_selections
            assert set(inventory) in ({"serial"}, {"serial", "rayon"})
            assert all(re.fullmatch(r"[0-9]+", str(i)) for i in inventory.values())
            inputs = {key: folder/"inventory"/f"{job}.log.txt" for key, job in inventory.items()}
            rows = list(round_selections.review(folder, inputs["serial"], inputs.get("rayon")))
            round_selections.check(rows)
            print(len(rows), "test counts verified from candidate test names")
    elif args.ledger:
        print(len(review.inputs(args.partial, campaign)[0]), "submissions verified")
    elif args.capture:
        review.capture(args.capture, args.partial, campaign)
        changes(campaign, False)
        evidence.interrupted(args.capture, folder, folder)
        evidence.reactive(args.capture, folder, folder)
        round_profiles.verify(folder, review, args.capture)
        if not args.partial:
            archive(folder, False)
            review.replay(campaign)
    else:
        with tempfile.TemporaryDirectory() as tmp:
            work = Path(tmp)
            # Rebuild inside scratch even for a read-only checkout.
            for path in folder.iterdir():
                (work/path.name).symlink_to(path)
            archived = review.Round(work, campaign.revision, campaign.render, campaign.references)
            archive(work, True)
            changed = review.replay(archived, defer_verdict=True)
            changes(archived, True)
            with tempfile.TemporaryDirectory() as retry:
                replay.attempts(work, Path(retry))
            with tempfile.TemporaryDirectory() as profile:
                replay.profiles(folder, Path(profile))
            round_profiles.verify(folder, review)
            # An actual mismatch still fails the command. Check the
            # interrupted and timing evidence even on that revision.
            print("Verified the archived comparisons, interruptions and timing profiles", flush=True)
            if changed:
                raise SystemExit(f"Review changed results: {changed}")


if __name__ == "__main__":
    main()
