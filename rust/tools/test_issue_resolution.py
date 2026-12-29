"""Local, read-only tests of the GitHub ledger state transitions."""
import json
from pathlib import Path
import tempfile
import unittest

from issue_resolution import (LEGACY_LABEL, LEGACY_SNAPSHOT, LINK, SHARED_INPUTS,
                              maintenance_snapshot, subsequent_reviews, verify_maintenance_note,
                              verify_portable_evaluation, verify_registered_evidence,
                              verify_fix_note, verify_hosted_wheel, verify_resolution, verify_upstream_delivery)


class FixDisclosure(unittest.TestCase):
    def setUp(self):
        self.row = {"fix_commit": "a"*40}
        self.branch = "feature/parallel-performance"
        self.link = LINK + "/commit/" + self.row["fix_commit"]
        self.note = f"- Branch: {self.branch}\n{self.link}\nNot in a production release."

    def test_structured_disclosure_requires_the_recorded_branch(self):
        verify_fix_note(1, self.row, self.note, self.branch)
        for note in (self.note.replace(self.branch, "rust-rewrite"),
                     self.note.replace(self.branch, self.branch + "-other"),
                     self.note.replace("- Branch: ", ""), self.note + "\n- Branch: rust-rewrite"):
            with self.subTest(note=note), self.assertRaises(AssertionError):
                verify_fix_note(1, self.row, note, self.branch)

    def test_historical_disclosure_is_still_required(self):
        verify_fix_note(1, self.row, self.note.replace(self.branch, "rust-rewrite"))
        with self.assertRaises(AssertionError):
            verify_fix_note(1, self.row, self.note)

    def test_release_and_commit_checks_apply_to_both_formats(self):
        for branch in (None, self.branch):
            note = self.note if branch else self.note.replace(self.branch, "rust-rewrite")
            for missing in ("production release", self.link):
                with self.subTest(branch=branch, missing=missing), self.assertRaises(AssertionError):
                    verify_fix_note(1, self.row, note.replace(missing, ""), branch)


class UpstreamEvidence(unittest.TestCase):
    def test_later_passing_job_remains_separate_from_published_evidence(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for name, job in (("original", "23"), ("candidate", "25")):
                (root / name).mkdir()
                (root / name / "receipts.tsv").write_text(f"job\tstate\texit\n{job}\tF\t0\n")
            review = dict(number="703", fix_commit="a"*40, pbs_jobs="23",
                          source_paths="src/x.rs", reports="original/receipts.tsv")
            entry = dict(issue="703", status="verified", rust_revision="a"*40, pbs="23",
                         rust_paths="src/x.rs", evidence="original/receipts.tsv",
                         decision="See candidate job 25 for a later replay.")
            verify_registered_evidence(review, entry, root)
            both = "original/receipts.tsv candidate/receipts.tsv"
            with self.assertRaises(AssertionError):
                verify_registered_evidence(review, dict(entry, evidence=both), root)
            with self.assertRaises(AssertionError):
                verify_registered_evidence(dict(review, reports=both),
                                           dict(entry, evidence=both, pbs="23 25"), root)

    def test_feature_closure_needs_its_own_commit_sources_and_passed_job(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "proof").mkdir()
            receipts = root / "proof/receipts.tsv"
            receipts.write_text("job\tstate\texit\n23\tF\t0\n24\tF\t1\n")
            register = root / "UPSTREAM_TRACKING.tsv"
            text = ("issue\tstatus\trust_revision\trust_paths\tevidence\tpbs\n"
                    "703\tverified\t" + "a" * 40 + "\tsrc/x.rs\tproof/receipts.tsv\t23\n")
            register.write_text(text)
            row = dict(number="703", classification="F", current_status="CLOSED",
                       resolution_stage="closed", blocks_delivery="no", fix_commit="a"*40,
                       pbs_jobs="23 24", source_paths="src/x.rs", reports="proof/receipts.tsv")
            verify_upstream_delivery(row, root)
            for change in (dict(number="704"), dict(fix_commit="b"*40), dict(reports="-"),
                           dict(source_paths="src/y.rs"), dict(pbs_jobs="24"), dict(blocks_delivery="yes")):
                with self.subTest(change=change), self.assertRaises(AssertionError):
                    verify_upstream_delivery(dict(row, **change), root)
            for invalid in (text.replace("verified", "pending"), text.replace("23", "24"),
                            text + text.splitlines(keepends=True)[1]):
                register.write_text(invalid)
                with self.assertRaises(AssertionError):
                    verify_upstream_delivery(row, root)


class PortableEvaluation(unittest.TestCase):
    def test_evaluation_needs_both_implementations_and_allocations(self):
        row = dict(classification="F", pbs_jobs="375894 375895 375902 375905",
                   source_paths="rsmpi/Cargo.toml rsmpi/src/lib.rs rsmpi/README.md",
                   reports="reports/9aci/README.md reports/9aci/build.md reports/9aci/375902.summary.tsv "
                           "reports/9aci/375905.summary.tsv reports/9aci/375905.events.tsv")
        verify_portable_evaluation(row)
        for field in ("pbs_jobs", "source_paths", "reports"):
            for value in row[field].split():
                with self.subTest(missing=value), self.assertRaises(AssertionError):
                    verify_portable_evaluation({**row, field: row[field].replace(value, "")})


class SubsequentReviews(unittest.TestCase):
    def test_updates_require_later_evidence_and_leave_the_archive_intact(self):
        prior = dict(state="OPEN", classification="D", metadata="verified",
                     checked_update="2026-12-25T00:00:00Z", comments="1", original_comments="0")
        event = dict(prior, state="CLOSED", comments="2", checked_update="2026-12-27T00:00:00Z")
        snapshot = {529: prior}
        later = subsequent_reviews(snapshot, {529: event, 574: dict(event, classification="E")})
        self.assertEqual(snapshot[529]["state"], "OPEN")
        self.assertEqual(set(later), {529, 574})
        self.assertEqual(later[529]["state"], "CLOSED")
        for change in (dict(comments="1"), dict(checked_update=prior["checked_update"]),
                       dict(classification="A"), dict(original_comments="1"), dict(metadata="reserved")):
            with self.subTest(change=change), self.assertRaises(AssertionError):
                subsequent_reviews(snapshot, {529: dict(event, **change)})
        with self.assertRaises(AssertionError):
            subsequent_reviews(later, {529: event})


class HostedWheel(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        commit = "b" * 40
        digest = "a" * 64
        wheel = "groove_nerdss-0.6.0-cp310-abi3-win_amd64.whl"
        url = LINK + "/actions/runs/111/job/222"
        self.row = dict(number="7", classification="E", source_paths="python/ci_wheel.py",
                        fix_commit=commit, verification_evidence="Actions 111", pbs_jobs="-",
                        reports="README.md build.json SHA256SUMS.txt python-3.12.1.json python-3.15.2.json")
        receipt = self.root / "reports/maintenance/hosted/7.json"
        receipt.parent.mkdir(parents=True)
        receipt.write_text(json.dumps(dict(id=222, run_id=111, runner_id=77, html_url=url,
            head_sha=commit, status="completed", conclusion="success", name="wheel (windows-2025)",
            labels=["windows-2025"])))
        (self.root / "README.md").write_text(url)
        (self.root / "SHA256SUMS.txt").write_text(digest + "  " + wheel)
        (self.root / "build.json").write_text(json.dumps(dict(host="windows-x86_64", os="Windows",
            label="windows-2025", revision=commit, run="111")))
        for version in ("3.12.1", "3.15.2"):
            (self.root / f"python-{version}.json").write_text(json.dumps(dict(passed=True,
                host="windows-x86_64", os="Windows", wheel=wheel, sha256=digest, interpreter=version)))

    def test_native_receipt_is_scoped_to_the_wheel_fix(self):
        verify_hosted_wheel(self.row, self.root)
        for change in [dict(classification="A"), dict(source_paths="pbs/package.pbs"),
                       dict(number="8"), dict(fix_commit="c"*40), dict(verification_evidence="Actions 112")]:
            with self.subTest(change=change), self.assertRaises(AssertionError):
                verify_hosted_wheel(dict(self.row, **change), self.root)
        for item in self.row["reports"].split():
            row = dict(self.row, reports=self.row["reports"].replace(item, ""))
            with self.subTest(missing=item), self.assertRaises(AssertionError):
                verify_hosted_wheel(row, self.root)

    def test_wrong_platform_artifact_or_failed_probe_is_rejected(self):
        for name, key, value in [("reports/maintenance/hosted/7.json", "conclusion", "cancelled"),
                                 ("build.json", "host", "linux-x86_64"),
                                 ("build.json", "run", "222"),
                                 ("python-3.12.1.json", "passed", False),
                                 ("python-3.15.2.json", "interpreter", "3.12.1"),
                                 ("python-3.15.2.json", "sha256", "f"*64)]:
            path = self.root / name
            original = path.read_text()
            path.write_text(json.dumps({**json.loads(original), key: value}))
            with self.subTest(file=name, field=key), self.assertRaises(AssertionError):
                verify_hosted_wheel(self.row, self.root)
            path.write_text(original)


class ResolutionStages(unittest.TestCase):
    def setUp(self):
        self.row = dict(current_status="OPEN", resolution_stage="resolution-posted",
                        blocks_delivery="yes", work_package="W15", correction="description",
                        classification="F", fix_commit="7" * 40, pbs_jobs="374483")
        self.observed = dict(state="OPEN", resolution_markers="1")

    def test_posted_is_open(self):
        verify_resolution(self.row, self.observed)
        for change in (dict(blocks_delivery="no"), dict(work_package="-"), dict(pbs_jobs="-"),
                       dict(fix_commit="-"), dict(current_status="CLOSED"),
                       dict(resolution_stage="closed"), dict(resolution_stage="review-note")):
            with self.subTest(change=change), self.assertRaises(AssertionError):
                verify_resolution({**self.row, **change}, self.observed)

    def test_closed_requires_readback(self):
        self.row.update(current_status="CLOSED", resolution_stage="closed", blocks_delivery="no")
        with self.assertRaises(AssertionError):
            verify_resolution(self.row, self.observed)
        self.observed.update(state="CLOSED")
        verify_resolution(self.row, self.observed)

    def test_missing_and_duplicate_explanations(self):
        for n in ("0", "2"):
            with self.subTest(markers=n), self.assertRaises(AssertionError):
                verify_resolution(self.row, dict(self.observed, resolution_markers=n))

    def test_note_does_not_imply_resolution(self):
        self.row.update(resolution_stage="review-note", correction="-", fix_commit="-")
        self.observed.update(resolution_markers="0")
        verify_resolution(self.row, self.observed)


class LegacyMaintenance(unittest.TestCase):
    def setUp(self):
        review = f"{LINK}/issues/2#issuecomment-123"
        url = f"{LINK}/issues/2#issuecomment-456"
        self.prior = dict(state="OPEN", classification="D", metadata="verified",
                          checked_update="2026-12-26T09:00:00Z", comments="1",
                          comment_url=review, resolution_markers="0")
        self.event = dict(state="CLOSED", state_reason="NOT_PLANNED", comments="2",
                          maintenance_url=url, maintenance_label=LEGACY_LABEL,
                          closed_at="2026-12-27T09:00:00Z", checked_update="2026-12-27T09:00:00Z")
        self.row = dict(current_status="CLOSED", classification="D", blocks_delivery="no",
                        resolution_url=review, resolution_stage="not-planned",
                        reports="reports/example/README.md", evidence_revision="a" * 40)
        self.obs = maintenance_snapshot({2: self.prior}, {2: self.event})[2]
        self.item = dict(stateReason="NOT_PLANNED", closedAt=self.event["closed_at"])
        self.note = dict(url=url, body=(
            f"Closing as **not planned**. {review} {LEGACY_SNAPSHOT} "
            f"{LINK}/blob/{'a' * 40}/rust/reports/example/README.md "
            "<!-- groove-legacy-cpp-2-not-planned -->"))

    def test_legacy_closure_preserves_review_without_a_fix(self):
        self.assertEqual(self.prior["state"], "OPEN")
        self.assertEqual(self.obs["comment_url"], self.row["resolution_url"])
        self.assertEqual(self.obs["resolution_markers"], "0")
        verify_resolution(self.row, self.obs)
        verify_maintenance_note(2, self.row, self.obs, self.item, {LEGACY_LABEL}, [self.note])

    def test_wrong_reason_class_or_evidence(self):
        for change in (dict(state_reason="COMPLETED"), dict(state="OPEN"), dict(comments="1"),
                       dict(maintenance_label="other"), dict(maintenance_url=self.prior["comment_url"]),
                       dict(checked_update="2026-12-25T09:00:00Z")):
            with self.subTest(change=change), self.assertRaises(AssertionError):
                maintenance_snapshot({2: self.prior}, {2: {**self.event, **change}})
        for change in (dict(classification="A"), dict(resolution_stage="closed"),
                       dict(blocks_delivery="yes"), dict(current_status="OPEN")):
            with self.subTest(change=change), self.assertRaises(AssertionError):
                verify_resolution({**self.row, **change}, self.obs)
        with self.assertRaises(AssertionError):
            verify_resolution(self.row, dict(self.obs, resolution_markers="1"))

    def test_shared_samples_are_excluded(self):
        for n in SHARED_INPUTS:
            event = dict(self.event, maintenance_url=f"{LINK}/issues/{n}#issuecomment-456")
            with self.subTest(number=n), self.assertRaises(AssertionError):
                maintenance_snapshot({n: self.prior}, {n: event})

    def test_live_note_requires_one_distinct_marker_and_original_links(self):
        labels = {LEGACY_LABEL}
        for item, tags, notes in (
                (dict(self.item, stateReason="COMPLETED"), labels, [self.note]),
                (self.item, set(), [self.note]),
                (self.item, labels, []),
                (self.item, labels, [self.note, self.note]),
                (self.item, labels, [dict(self.note, body=self.note["body"].replace("123", "789"))]),
                (self.item, labels, [dict(self.note, body=self.note["body"].replace("example", "wrong"))])):
            with self.subTest(item=item, labels=tags, count=len(notes)), self.assertRaises(AssertionError):
                verify_maintenance_note(2, self.row, self.obs, item, tags, notes)


if __name__ == "__main__":
    unittest.main()
