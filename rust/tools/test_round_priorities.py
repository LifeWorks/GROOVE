"""Review labels can differ from PBS modes and a ledger can include prior replays."""
from unittest import TestCase, main

from round_priorities import review_for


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
