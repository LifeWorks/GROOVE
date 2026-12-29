"""Cancel a live local child and retain both its receipt and that of a queued replica."""
from concurrent.futures import ThreadPoolExecutor
import json
from pathlib import Path
import sys
import time

from groove import _native

fixture = Path("source/rust/tests/fixtures/sites/replay").absolute()
job = _native.Launch()
job.input = fixture / "model.inp"
job.coordinates = fixture / "coords.txt"
job.seed = 201
program = Path("hold").absolute()
program.write_text(f"#!{sys.executable}\nfrom pathlib import Path\nimport time\n"
                   "Path('awake').touch()\ntime.sleep(20)\n")
program.chmod(0o700)
stop = _native.Stop()
root = Path("cancelled")
with ThreadPoolExecutor(max_workers=1) as runner:
    future = runner.submit(job.run, program, root, [1, 2], 1, stop=stop)
    deadline = time.monotonic() + 8
    while not (root/"1/awake").exists() and not future.done() and time.monotonic() < deadline:
        time.sleep(0.02)
    stop.request()
    results = [json.loads(text) for text in future.result(timeout=3)]
assert (root/"1/awake").is_file()
assert not (root/"2/awake").exists()
assert [r["seed"] for r in results] == [201, 202]
assert all(r["status"] == "cancelled" and r["error"] == "cancelled by user" for r in results)
assert results == [json.loads(text) for text in _native.status(root)]
print("PASS one active and one queued cancellation with retained seeds and receipts")
