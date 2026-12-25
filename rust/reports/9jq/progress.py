"""Exercise individual writes to a shared progress log across the four workers."""
from concurrent.futures import ThreadPoolExecutor
from contextlib import redirect_stdout
import io
from pathlib import Path
import sys
import time

sys.path.insert(0, str(Path(__file__).resolve().parents[2]/"pbs"))
from plane_demand import progress


class Interleaved(io.StringIO):
    def write(self, text):
        time.sleep(0.0001)
        return super().write(text)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    messages = [(label, f"case-{i}", str(i+1)) for i in range(16) for label in ("Begin", "End", "Failed")]
    output = Interleaved()
    with redirect_stdout(output), ThreadPoolExecutor(max_workers=4) as pool:
        tasks = [pool.submit(progress, *items) for items in messages]
        for task in tasks:
            task.result()
    assert sorted(output.getvalue().splitlines()) == sorted(" ".join(items) for items in messages)
    print("Verified", len(messages), "complete lines from four workers")
