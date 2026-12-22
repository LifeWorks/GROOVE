"""Verify the separation of incomplete launches from completed comparisons."""
from unittest import TestCase, main
from unittest.mock import patch
import check


class Interruptions(TestCase):
    def test_log_evidence(self):
        for code, line, issue in [
            ("1", "node n048 exiting improperly.", "246"),
            ("1", "subprocess.TimeoutExpired: command", "247"),
            ("124", "reached limit", "247"),
            ("137", "Killed timeout --kill-after=5s 90s mpiexec", "247"),
        ]:
            with self.subTest(line=line):
                data = f"{line}\nexit={code}\n".encode()
                self.assertEqual(check.reason(data, {"exit": code}), issue)

    def test_keep_completed_failures(self):
        with self.assertRaises(ValueError):
            check.reason(b"combined free_R paired 0\nexit=1\n", {"exit": "1", "job": "319003"})
        with self.assertRaises(ValueError):
            check.reason(b"exit=137\n", {"exit": "137", "job": "1"})
        with self.assertRaises(AssertionError):
            check.reason(b"exit=0\n", {"exit": "124", "job": "2"})

    def test_missing_queue_measurement(self):
        read = check.read

        def incomplete(path):
            rows = read(path)
            return rows[1:] if path.name == "decisions.tsv" else rows

        with patch.object(check, "read", incomplete), self.assertRaises(AssertionError):
            check.inputs(check.here)

    def test_altered_retry(self):
        jobs, receipts = check.inputs(check.here)
        sample = check.read(check.here/"replacements.tsv")
        issues = {r["from_job"]: r["issue"] for r in sample}
        check.link_retries(jobs, receipts, issues)
        read = check.read
        for field in ("variables", "script", "cores", "limit"):
            def change(path):
                rows = read(path)
                for row in rows:
                    if field in row and row["job"] == sample[0]["to_job"]:
                        row[field] += "0"
                return rows

            with self.subTest(field=field), patch.object(check, "read", change), self.assertRaises(AssertionError):
                check.link_retries(jobs, receipts, issues)

    def test_absent_results_cannot_be_substituted(self):
        check.missing_output()
        read = check.read

        def change(path):
            rows = read(path)
            if path == check.root/"tables.tsv":
                for row in rows:
                    if row["job"] == "319302":
                        row["job"] = "319217"
            return rows

        with patch.object(check, "read", change), self.assertRaises(AssertionError):
            check.missing_output()


if __name__ == "__main__":
    main()
