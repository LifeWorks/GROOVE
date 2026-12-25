"""The number of copied rate lines follows the continuation chain."""
import unittest

from check import rate_markers


class RateLog(unittest.TestCase):
    def test_chained(self):
        previous = 0
        for count in range(1, 5):
            log = ["Input rate 10000000", "integrator.o: OK"] + ["Input rate 10000000"]*previous
            previous = rate_markers(log, previous)
            self.assertEqual(previous, count)

    def test_incomplete_or_changed(self):
        for log in (["Input rate 10000000"]*2, ["Input rate 10000000"]*4,
                    ["Input rate 10000000"]*2+["Input rate 1000000"]):
            with self.assertRaises(AssertionError):
                rate_markers(log, 2)


if __name__ == "__main__":
    unittest.main()
