"""Local, read-only tests of the GitHub ledger state transitions."""
import unittest

from issue_resolution import verify_resolution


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


if __name__ == "__main__":
    unittest.main()
