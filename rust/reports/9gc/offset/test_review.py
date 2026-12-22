"""Check the precise scope of the attribution for the #237 release change."""
from unittest import TestCase, main
from unittest.mock import patch

import release_review as review


class Review(TestCase):
    def setUp(self):
        self.old = review.rows(review.here/"before_concurrent.tsv")
        self.new = review.rows(review.here/"after_concurrent.tsv")

    def test_reproduce(self):
        self.assertEqual(review.verify_pairs(review.rows(review.stage/"baseline.tsv")),
                         (review.here/"changes.tsv").read_text())

    def test_keep_the_three_original_failures(self):
        baseline = review.rows(review.stage/"baseline.tsv")
        row = next(r for r in baseline if r["test"] == "crossing")
        row.update(previous=row["current"], same="1")
        with self.assertRaises(AssertionError):
            review.verify_pairs(baseline)

    def test_reject_other_fields(self):
        for key in ("count", "rng", "rs_cross", "native", "seed", "import_delta"):
            with self.subTest(key=key):
                changed = [r.copy() for r in self.new]
                changed[15][key] = "other"
                with self.assertRaises(AssertionError):
                    review.compare_rows("concurrent", self.old, changed)

    def test_additional_changed_row(self):
        self.new[0]["native"] = "0"
        with self.assertRaises(AssertionError):
            review.compare_rows("concurrent", self.old, self.new)

    def test_missing_historical_results(self):
        read = review.rows

        def change(path):
            records = read(path)
            if path == review.here/"receipts.tsv":
                records[0]["state"] = "R"
            return records

        with patch.object(review, "rows", change), self.assertRaises(AssertionError):
            review.verify_pairs(read(review.stage/"baseline.tsv"))


if __name__ == "__main__":
    main()
