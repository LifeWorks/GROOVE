"""Exercise only the real driver's completion protocol, without running a calculation."""
from hashlib import sha256
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory
from unittest import TestCase, main

here = Path(__file__).resolve().parent
script = (here.parents[1]/"pbs/plane_rows.pbs").read_text()
setup = script[script.index("trap '"):script.index("export LC_ALL")]
finish = script[script.index('test "$(wc -l <progress.tsv)"'):]


class Completion(TestCase):
    def run_case(self, action, count=220, manifest=True):
        with TemporaryDirectory() as work:
            root = Path(work)
            folder = root/"source"
            folder.mkdir()
            (folder/"sample").write_bytes(b"ok" if manifest else b"different")
            (root/"manifest.sha256").write_text(sha256(b"ok").hexdigest()+"  sample\n")
            (root/"rows_sample.tsv").write_text("test\n")
            progress = root/"progress.tsv"
            content = (here/"progress.tsv").read_text()
            self.assertEqual(len(content.splitlines()), 220)
            content += "extra\n"*(count-220)
            progress.write_text(content)
            result = subprocess.run(["bash","-c","set -euo pipefail\nRATE=10000000\n"+setup+action+"\n"+finish],
                                    cwd=root, capture_output=True, text=True, timeout=5)
            self.assertEqual(progress.read_text(),content)
            self.assertEqual(result.stdout.splitlines()[-1],f"exit={result.returncode}")
            return result.returncode

    def test_incomplete(self):
        self.assertNotEqual(self.run_case(":"),0)

    def test_stale_status(self):
        self.assertNotEqual(self.run_case("exit 0"),0)

    def test_termination_of_test_shell(self):
        self.assertEqual(self.run_case('kill -TERM "$BASHPID"'),143)

    def test_failure(self):
        self.assertEqual(self.run_case("exit 17"),17)

    def test_failed_manifest(self):
        self.assertNotEqual(self.run_case(":",352,False),0)

    def test_completed(self):
        self.assertEqual(self.run_case(":",352),0)


if __name__=="__main__":
    main()
