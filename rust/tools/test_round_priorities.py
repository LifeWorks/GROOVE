"""Review labels can differ from PBS modes and a ledger can include prior replays."""
from unittest import TestCase, main

from round_priorities import result_tables, review_for


class TableTests(TestCase):
    def setUp(self):
        self.key = dict(test="back", job="357867", file="return.tsv")
        self.queue = {"back": self.key}
        self.decisions = {"back": dict(changes="exit,inventory,return.tsv")}
        self.row = dict(self.key, expected="sha", observed="-", match="0")

    def tables(self, rows, raw):
        return result_tables(self.queue, self.decisions, rows, raw, 1)

    def test_report_acknowledged_missing_file(self):
        results, missing = self.tables([self.row], [])
        self.assertEqual(results["back"], [])
        self.assertEqual(missing["back"], ["return.tsv"])

    def test_inconsistent_absence_is_an_error(self):
        for comparison, actual in [([dict(self.row, match="1")], []),
                                   ([self.row], [self.key]), ([], []),
                                   ([self.row, self.row], [])]:
            with self.assertRaises(ValueError):
                self.tables(comparison, actual)
        self.decisions["back"]["changes"] = "exit,return.tsv"
        with self.assertRaisesRegex(ValueError, "unconfirmed"):
            self.tables([self.row], [])

    def test_present_files_must_have_a_unique_inventory_row(self):
        row = dict(self.row, observed="sha", match="1")
        self.assertEqual(self.tables([row], [self.key])[0]["back"], ["return.tsv"])
        for actual in [[], [self.key, self.key], [dict(self.key, job="100")]]:
            with self.assertRaises(ValueError):
                self.tables([row], actual)


class ReviewTests(TestCase):
    def setUp(self):
        self.queue = {}
        self.receipts = {}
        for label, stage, mode, job in (("previous", "9lf", "replay", "347431"),
                                        ("final", "9mg", "complete", "348010"),
                                        ("replay", "9mg", "replay", "348011")):
            args = f"REVISION=r{job},STAGE={stage},MODE={mode}"
            self.queue[label] = dict(job=job, queue="q", variables=args)
            self.receipts[label] = dict(job=job, queue="q", state="F", exit="1")

    def test_label_is_only_a_join_key(self):
        for mode, label in (("complete", "final"), ("replay", "replay")):
            receipt, rev = review_for("9mg", mode, self.queue, self.receipts)
            self.assertEqual(receipt, self.receipts[label])
            self.assertEqual(rev, "r"+receipt["job"])

    def test_missing_and_ambiguous_modes(self):
        with self.assertRaisesRegex(ValueError, "found 0"):
            review_for("9lf", "complete", self.queue, self.receipts)
        self.queue["complete"] = self.queue["final"]
        with self.assertRaisesRegex(ValueError, "found 2"):
            review_for("9mg", "complete", self.queue, self.receipts)

    def test_receipt_must_match(self):
        for change in (dict(job="0"), dict(queue="other"), dict(state="R"), None):
            receipts = {} if change is None else {"final": dict(self.receipts["final"], **change)}
            with self.assertRaisesRegex(ValueError, "wrong review receipt"):
                review_for("9mg", "complete", self.queue, receipts)


if __name__ == "__main__":
    main()
