"""Exercise the serial name inventory before accepting a new common plan."""
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

import round_selections as names

CI = """Testing abc
     Running tests/coupled.rs (/tmp/example)
running 3 tests
test transit::first ... ok
test compartment::other ... ok
test transit::extra ... ignored, scheduled on PBS
test result: ok. 2 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.42s
     Running unittests src/lib.rs (/tmp/example)
running 2 tests
test rigid::compartment_cell ... ok
test sphere::exterior ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
exit=0
"""


class Inventory(unittest.TestCase):
    def read(self, text=CI):
        with TemporaryDirectory() as tmp:
            path = Path(tmp)/"ci.txt"
            path.write_text(text)
            return names.read_log(path, "abc")

    def test_two_independent_filters(self):
        row = {"script": "rust/pbs/rigid_regions.pbs", "variables": "REVISION=@candidate,COMPARTMENT_TESTS=1"}
        chosen = names.select(row, self.read())
        self.assertEqual(chosen, [("tests/coupled.rs", "transit::first"), ("src/lib.rs", "rigid::compartment_cell")])
        names.check([("filtered", 2, chosen)])
        with self.assertRaisesRegex(ValueError, "filtered expected 1, selected 2"):
            names.check([("filtered", 1, chosen)])

    def test_command_output_before_the_status(self):
        self.assertEqual(self.read(), self.read(CI.replace("first ... ok", "first ... simulation\nstep 3\nok")))

    def test_missing_or_duplicate_names(self):
        for altered in (CI.replace("test transit::first ... ok\n", ""),
                        CI.replace("transit::extra", "transit::first"), CI.replace("1 ignored", "2 ignored")):
            with self.assertRaises(ValueError):
                self.read(altered)

    def test_wrong_revision_and_failure(self):
        for altered in (CI.replace("Testing abc", "Testing def"), CI.replace("exit=0", "exit=1"),
                        CI[:CI.index("test result")]+"exit=0\n"):
            with self.assertRaises(ValueError):
                self.read(altered)


if __name__ == "__main__":
    unittest.main()
