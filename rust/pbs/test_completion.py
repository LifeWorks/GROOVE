"""Check PBS completion markers in isolated shells without running simulations."""
from pathlib import Path
import shlex
import subprocess
import unittest


class Completion(unittest.TestCase):
    def test_observation_and_trajectory_markers(self):
        root = Path(__file__).resolve().parent
        for name in ("dynamic_observations", "mixed_observations", "legacy_xyz",
                     "rigid_regions", "domain_assemblies", "site_switch", "plane_rows"):
            script = root / (name + ".pbs")
            subprocess.run(["bash", "-n", script], check=True)
            lines = script.read_text().splitlines()
            traps = [s for s in lines if s.startswith("trap '")]
            self.assertEqual(len(traps), 2, name)
            self.assertEqual(lines[-2], "trap - EXIT", name)
            self.assertEqual(shlex.split(lines[-1]), ["echo", "exit=0"], name)
            for command, code in [("true", 0), ("false", 1), ("exit 7", 7),
                                  ("exit 0", 1), ("kill -TERM $$", 143)]:
                with self.subTest(script=name, command=command):
                    probe = "\n".join(["set -euo pipefail", *traps, command, *lines[-2:]])
                    observed = subprocess.run(["bash", "-c", probe], capture_output=True, text=True)
                    self.assertEqual(observed.returncode, code)
                    self.assertEqual(observed.stdout, f"exit={code}\n")


if __name__ == "__main__":
    unittest.main()
