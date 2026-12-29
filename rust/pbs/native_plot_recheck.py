"""Replay only the changed chart on the same display with the same timed controls."""
from pathlib import Path
import csv
import hashlib
import os
import shutil
from statistics import median
import subprocess
from tempfile import TemporaryDirectory

root = Path.cwd()
event_path = root / "source/rust/pbs/native_perf_desktop.events"
events = event_path.read_text()
start = events.rindex("key ctrl+o", 0, events.index("type series"))
end = events.index("shot multicurve") + len("shot multicurve")
events = "expect Welcome\nwait 280\nmove 1170 740\n"+events[start:end]+"\nkey esc\n"
keys = ("series", "switch", "add_curve")
(root / "events").write_text(events)
samples = {k: [] for k in keys}
ref = Path(os.environ["REFERENCE"]) / "trials/desktop07-3/series/export-001"
with (root / "chart.tsv").open("x") as f:
    writer = csv.writer(f, delimiter="\t", lineterminator="\n")
    writer.writerow(["trial", "metric", "ms"])
    for n in range(4):
        dest = root / f"trial-{n}"
        with TemporaryDirectory(prefix="groove-chart-", dir="/tmp") as t:
            trial = Path(t)
            shutil.copytree(root / "data/series", trial/"series")
            try:
                with (trial/"app.log").open("w") as out, (trial/"actions.txt").open("w") as log:
                    app = subprocess.Popen([root/"bin/groove-studio"], cwd=trial,
                                           stdout=out, stderr=subprocess.STDOUT)
                    try:
                        subprocess.run([root/"bin/x11_drive"], input=events, text=True,
                                       cwd=trial, check=True, stdout=log, stderr=log, timeout=45)
                        assert app.wait(timeout=10) == 0
                    finally:
                        if app.poll() is None:
                            app.kill()
                            app.wait()
                for ext in ("csv", "svg", "png"):
                    name = "counts." + ext
                    binary = (trial/"series/export-001"/name).read_bytes()
                    assert binary == (ref/name).read_bytes()
                    print(n, name, hashlib.sha256(binary).hexdigest())
                for line in (trial/"actions.txt").read_text().splitlines():
                    if line.startswith("SAMPLE\t"):
                        _, metric, seconds = line.split()
                        if metric in keys:
                            ms = round(float(seconds)*1000, 3)
                            samples[metric].append(ms)
                            writer.writerow([n, metric, ms])
            finally:
                shutil.copytree(trial, dest)
for name, values in samples.items():
    assert len(values) == 4
    print(name, "median ms", median(values[1:]), "all trials", values)
print("PASS every fixed-plot CSV, PNG and SVG matches the original timed export byte for byte")
