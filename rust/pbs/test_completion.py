"""Check PBS completion markers in isolated shells without running simulations."""
from pathlib import Path
import os
import shlex
import subprocess
import tempfile
import unittest


class Completion(unittest.TestCase):
    def test_observation_and_trajectory_markers(self):
        root = Path(__file__).resolve().parent
        for name in ("dynamic_observations", "mixed_observations", "legacy_xyz",
                     "rigid_regions", "domain_assemblies", "domain_scale", "domain_rigid",
                     "site_switch", "plane_rows", "common_review", "round_replay",
                     "domain_coupled", "regression_round"):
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

    def test_scaling_hardware_must_match_the_allocation(self):
        script = Path(__file__).with_name("domain_scale.pbs").read_text()
        begin = script.index('echo "Reading hardware')
        end = script.index("cp rust/tests/fixtures", begin)
        probe = script[begin:end]
        self.assertIn("timeout --kill-after=5s 90s mpiexec", probe)
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            nodes = root / "allocation"
            nodes.write_text("4 a\n4 b\n")
            launcher = root / "mpiexec"
            launcher.write_text('#!/bin/bash\ncat "$run/sample"\nexit "$status"\n')
            launcher.chmod(0o700)
            a, b = "a Model name: cpu-a\n", "b Model name: cpu-b\n"
            for sample, code, expected in [
                    (b + a, 0, 0), (a, 0, 1), ("", 0, 1), (a + a, 0, 1),
                    (a + "b \n", 0, 1), (a + "c Model name: cpu-c\n", 0, 1),
                    (a + b, 124, 124), (a + b, 2, 2)]:
                with self.subTest(sample=sample, code=code):
                    (root / "sample").write_text(sample)
                    env = dict(os.environ, run=tmp, status=str(code), PBS_NODEFILE=str(nodes),
                               PATH=tmp + os.pathsep + os.environ["PATH"])
                    result = subprocess.run(["bash", "-c", "set -euo pipefail\n" + probe],
                                            env=env, capture_output=True, text=True)
                    self.assertEqual(result.returncode, expected, result.stderr)
                    self.assertEqual((root / "hardware").read_text(),
                                     "".join(sorted(sample.splitlines(True))))


if __name__ == "__main__":
    unittest.main()
