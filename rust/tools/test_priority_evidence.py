"""Lightweight regression tests for the generated review index. No PBS queries."""
from csv import DictReader
from io import StringIO
from unittest import TestCase, main
from unittest.mock import patch

import feature_matrix
import priority_evidence as evidence


class ReviewIndex(TestCase):
    def render(self):
        return evidence.render(feature_matrix.RUST, feature_matrix.ROUND)

    def reject(self, path, change, expected):
        original = evidence.read
        target = feature_matrix.RUST / "reports" / feature_matrix.ROUND / path

        def edited(file):
            rows = original(file)
            if file == target:
                change(rows)
            return rows

        with patch.object(evidence, "read", edited), self.assertRaisesRegex(ValueError, expected):
            self.render()

    def test_coverage_and_original_decision(self):
        _, tsv = self.render()
        index = list(DictReader(StringIO(tsv), delimiter="\t"))
        self.assertEqual({r["priority"] for r in index}, {f"P{i}" for i in range(12)})
        self.assertEqual(len({r["solver"] for r in index}), 1)
        self.assertEqual([(r["priority"], r["test"], r["exit"]) for r in index if r["exit"]!="0"],
                         [("P11", "domain_planes", "1")])
        self.assertTrue(all(r["driver"] != r["solver"] for r in index
                            if r["test"] in ("capture", "verify")))

    def test_pending_and_missing_receipts(self):
        self.reject("receipts.tsv", lambda rows: rows[0].update(state="R"), "pending")
        self.reject("chains/receipts.tsv", lambda rows: rows.pop(), "missing receipts")

    def test_wrong_solver(self):
        def change(rows):
            rows[0]["variables"] = "REVISION=" + "0"*40
        self.reject("queue.tsv", change, "one solver revision")
        self.reject("hybrid/queue.tsv", change, "different solver")

    def test_wrong_parent(self):
        def change(rows):
            args = rows[0]["variables"].split(",")
            rows[0]["variables"] = ",".join(
                "THREAD_JOB=0.bcm11" if a.startswith("THREAD_JOB=") else a for a in args)
        self.reject("chains/queue.tsv", change, "wrong parent")

    def test_wrong_review_stage(self):
        def change(rows):
            row = rows[0]
            row["variables"] = row["variables"].replace("STAGE="+feature_matrix.ROUND, "STAGE=9ga")
        self.reject("review/queue.tsv", change, "wrong round")

    def test_duplicated_and_misattributed_results(self):
        self.reject("outcomes.tsv", lambda rows: rows.__setitem__(0, rows[1]), "outcome coverage")
        self.reject("outcomes.tsv", lambda rows: rows[0].update(job="0"), "^0$")

    def test_downstream_source(self):
        def swap(rows):
            gui = next(r for r in rows if r["test"] == "consumers")
            downstream = next(r for r in rows if r["test"] == "downstream")
            downstream["job"] = gui["job"]
        self.reject("tables.tsv", swap, "wrong producing job for downstream/results.tsv")

    def test_segment_history_source(self):
        def swap(rows):
            history = next(r for r in rows if r["test"] == "history_compare_join"
                           and r["file"] == "segments.tsv")
            history["sha256"] = "0"*64
        self.reject("tables.tsv", swap, "wrong source for segments.tsv")

    def test_incomplete_or_changed_intervals(self):
        self.reject("review/ensembles.tsv", lambda rows: rows.pop(), "incomplete ensemble")
        self.reject("review/ensembles.tsv", lambda rows: rows[0].update(intervals_sha256="0"*64),
                    "domain_physics")
        self.reject("review/ensembles.tsv", lambda rows: rows[0].update(rows_per_table="0"),
                    "layout row count")

    def test_changed_original_protocol(self):
        self.reject("review/ensembles.tsv", lambda rows: rows[0].update(protocol_sha256="0"*64),
                    "review 9cl/protocol.md")

    @patch.object(feature_matrix, "ROUND", "9gc")
    def test_9gc_replacement_accounting(self):
        self.reject("absent/replacements.tsv", lambda rows: rows.clear(), "missing absent records")
        self.reject("attempts/replacements.tsv",
                    lambda rows: rows[1].update(to_job=rows[0]["to_job"]), "invalid replacement pair")
        self.reject("attempts/replacements.tsv",
                    lambda rows: rows[1].update(test="domain_planes"), "wrong replacement result")

    @patch.object(feature_matrix, "ROUND", "9gc")
    def test_9gc_table_review(self):
        self.reject("offset/changes.tsv", lambda rows: rows.pop(), "wrong release review")
        self.reject("offset/changes.tsv", lambda rows: rows[0].update(test="concurrent"),
                    "wrong release review")


if __name__ == "__main__":
    main()
