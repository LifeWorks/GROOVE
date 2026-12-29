"""Bounded desktop comparison. Run only under native_perf.pbs on one host."""
from __future__ import annotations

from collections import defaultdict
import csv
import hashlib
import json
import os
from pathlib import Path
import shutil
import statistics
import struct
import subprocess as sp
import sys
import tarfile
from tempfile import TemporaryDirectory
from time import perf_counter_ns as now
from urllib.parse import unquote, urlsplit
import xml.etree.ElementTree as et

RUN = Path.cwd()
SRC = RUN / "source"
APP = "desktop07"
QT = "qt06"
OLD = "explorer06"
PROFILES = (OLD, QT, APP)
FAMILIES = {
    "A": ["install", "map", "redraw", "resize", "close"],
    "B": ["open_model", "edit", "check"],
    "C": ["running", "active_switch", "progress_after_receipt", "cancel"],
    "D": ["directory", "series", "matrix"],
    "E": ["switch", "add_curve"],
    "F": ["csv", "png", "csv_svg", "csv_svg_png"],
}
FAMILY = {name: letter for letter, tasks in FAMILIES.items() for name in tasks}
EXPECTED = {
    OLD: set(FAMILIES["A"] + ["directory", "series", "switch", "csv_svg"]),
    QT: set(FAMILY) - {"csv_svg", "csv_svg_png", "directory", "matrix"},
    APP: set(FAMILY) - {"csv_svg", "png"},
}
FIELDS = ["family", "name", "application", "trial", "time_ns", "archive_bytes",
          "file_bytes", "disk_bytes", "third_party_python", "rust_notices"]
DATA = SRC / "rust/reports/io05/performance"
BINS = RUN / "bin"


def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()


def collect(root):
    """Authenticate local packages against the archive lists and pinned Qt resolution."""
    old = Path(os.environ["PACKAGES_060"])
    current = Path(os.environ["STUDIO_BUILD"]) / "artifacts"
    cache = root / "cache"
    cache.mkdir()
    payload = {k: [] for k in PROFILES}

    def copy(file, digest, profile):
        dst = cache / file.name
        shutil.copyfile(file, dst)
        assert sha(dst) == digest, file
        payload[profile].append(dst)
        with (RUN / "inputs.sha256").open("a") as f:
            f.write(f"{digest}  {file.name}\n")
        return dst

    def package(folder, glob, profile):
        p, = folder.glob(glob)
        hashes = {n: h for h, n in [s.split() for s in (folder/"SHA256SUMS").read_text().splitlines()]}
        return copy(p, hashes[p.name], profile)

    for source, name, profile in (
        (old, "groove-studio-0.6.0-*-linux-x86_64.tar.gz", OLD),
        (current, "groove-studio-0.7.0-*-linux-x86_64.tar.gz", APP),
        (old, "groove-7297914a8bfa-x86_64-unknown-linux-gnu.tar.gz", QT),
        (old, "groove_nerdss-0.6.0-*-manylinux_2_34_x86_64.whl", QT),
    ):
        package(source, name, profile)
    for item in json.loads(Path(os.environ["REPORT_060"]).read_text())["install"]:
        info = item["download_info"]
        src = Path(unquote(urlsplit(info["url"]).path))
        if not src.name.startswith("groove_nerdss-"):
            copy(src, info["archive_info"]["hashes"]["sha256"], QT)
    archive = DATA / "observations.tar.gz"
    assert sha(archive) == (DATA / "SHA256SUMS").read_text().split()[0]
    with tarfile.open(archive) as a:
        a.extractall(root / "data", filter="data")
    assert len(list((root / "data/collection").glob("*/DATA/copy_numbers_time.dat"))) == 1944
    return payload


def timed_install(files, install, log, profile, runtime):
    install.mkdir()
    tick = now()
    sp.run(["tar", "-xzf", files[0], "--strip-components=1", "-C", install], check=True)
    if profile == QT:
        prefix = install / "venv"
        cmd = [sys.executable, "-IB", RUN/"baseline/rust/python/install.py", files[1], prefix,
               "--profile", "desktop", "--wheelhouse", files[1].parent]
        with (log / "setup.log").open("wb") as out:
            sp.run(cmd, check=True, stdout=out, stderr=sp.STDOUT, env=runtime)
    elapsed = now() - tick
    notices, deps = 0, 0
    if profile == QT:
        deps = len((prefix / "installed.txt").read_text().splitlines()) - 1
        assert deps == len(files)-2
        for name in ["install.log", "installed.txt"]:
            shutil.copyfile(prefix / name, log / name)
        command = [prefix/"bin/python", "-IB", "-m", "groove", "gui"]
        runtime["GROOVE_DESKTOP_ENGINE"] = str(install / "bin/groove")
    else:
        command = [install / "bin/groove-studio"]
        notices = len((install/"licenses/index.tsv").read_text().splitlines())-1
        version = "0.7.0" if profile == APP else "0.6.0"
        assert sp.check_output([command[0], "--version"], text=True).strip() == "groove-studio "+version
    sp.run(["sha256sum", "--quiet", "--strict", "-c", "SHA256SUMS"], check=True, cwd=install)
    stats = [p.stat() for p in install.rglob("*") if p.is_file() and not p.is_symlink()
             and p.name not in ("install.log", "installed.txt")]
    sizes = [sum(p.stat().st_size for p in files), sum(s.st_size for s in stats),
             sum(s.st_blocks for s in stats)*512, deps, notices]
    return elapsed, command, sizes


def startup(command, env, folder):
    with (folder / "window.stderr").open("wb") as err:
        trace = sp.check_output([BINS / "map_time", *command], text=True, stderr=err,
                                cwd=folder, env=dict(env, GROOVE_TIMING_RESIZE="1"), timeout=80)
    (folder / "window.txt").write_text(trace)
    values = {row.split()[0][:-3]: int(row.split()[1]) for row in trace.splitlines()
              if len(row.split()) == 2 and row.split()[0].endswith("_ns")}
    assert 0 < values["map"] < values["redraw"] and values["close"] > 0, trace
    return values


def exercise(program, loc, env, profile):
    if profile == QT:
        with (loc/"actions.log").open("wb") as log:
            sp.run([program[0], "-IBu", SRC/"rust/tools/native_perf_qt.py"],
                   cwd=loc, env=env, stdout=log, stderr=sp.STDOUT, timeout=90, check=True)
        return json.loads((loc/"timings.json").read_text())

    name = "viewer" if profile == OLD else "desktop"
    events = SRC / f"rust/pbs/native_perf_{name}.events"
    trace = loc / "actions.log"
    with (loc/"app.log").open("wb") as out, events.open("rb") as actions, trace.open("wb") as log:
        cmd = [*program, "--out", "export"] if profile == OLD else program
        app = sp.Popen(cmd, cwd=loc, env=env, stdout=out, stderr=sp.STDOUT)
        try:
            sp.run([BINS/"x11_drive"], cwd=loc, env=env, stdin=actions, stdout=log,
                   stderr=sp.STDOUT, timeout=90, check=True)
            assert app.wait(timeout=10) == 0
        finally:
            if app.poll() is None:
                app.kill()
                app.wait()
    return {row.split()[1]: round(1e9 * float(row.split()[2])) for row in trace.read_text().splitlines()
            if row.startswith("SAMPLE\t")}


def check(loc, profile):
    """Every profile must have exported all 1001 rows and the requested series."""
    data = loc / "series/box_bind_protein/DATA/copy_numbers_time.dat"
    with data.open() as stream:
        original = list(csv.reader(stream))
    assert len(original) == 1002 and original[0][2] == "A(a)"
    exported = {QT: loc, APP: loc / "series/export-001", OLD: loc / "export"}[profile]
    csv_path = exported / "counts.csv"
    with csv_path.open() as stream:
        values = list(csv.reader(stream))
    assert values[0] == ["Time (s)", "A(a)"] and len(values) == len(original), values[:2]
    numeric = [(float(t), int(float(y))) for t, y in values[1:]]
    assert [(float(t), float(y)) for t, y in values[1:]] == [
        (float(row[0]), float(row[2])) for row in original[1:]]
    if profile == OLD:
        svg = et.parse(exported/"counts.svg")
        coords = [(float(p.get("data-x")), float(p.get("data-y")))
                  for p in svg.findall(".//{*}circle[@data-x]")]
        assert coords == numeric, (coords[:2], numeric[:2])
    if profile != OLD:
        assert (exported/"counts.png").read_bytes().startswith(b"\x89PNG\r\n\x1a\n")
        receipts = list(loc.glob("long/*/1/run.json"))
        assert len(receipts) == 1
        record = json.loads(receipts[0].read_text())
        assert record["status"] == "cancelled" and record["seed"] == 123, record
        assert (loc / "example/model.inp").read_bytes() == (SRC/"rust/tests/fixtures/sites/replay/model.inp").read_bytes()
        assert (loc / "example/model-edited.inp").read_bytes() == (
            loc / "example/model.inp").read_bytes().replace(b"nItr = 5", b"nItr = 7")
        trace = receipts[0].parent / "DATA/copy_numbers_time.dat"
        prefix = trace.read_bytes().splitlines()[:202]
        assert len(prefix) == 202 and prefix[-1].startswith(b"0.01,")
        common = RUN / "progress.dat"
        if not common.exists():
            common.write_bytes(b"\n".join(prefix)+b"\n")
        assert prefix == common.read_bytes().splitlines()
    if profile == APP:
        # At 1,001 samples the native vector uses one full-resolution polyline.
        # Reproject all samples with the canvas f32 arithmetic and four-digit SVG precision.
        plot = et.parse(exported / "counts.svg").find(".//{*}g[@id='data']")
        data = {k[5:]: float(v) for k, v in plot.attrib.items()
                if k.startswith("data-") and k != "data-log10"}
        assert data["scale"] == 1e6 and plot.get("data-log10") == "false"
        group, = plot.findall("{*}g[@data-series='A(a)']")
        line, legend = group.findall("{*}polyline")
        swatch = [(float(x), float(y)) for x, y in
                  (s.split(",") for s in legend.get("points").split())]
        (left, h), (right, k) = swatch
        assert h == k and h > data["bottom"] and left < right
        assert legend.get("stroke") == line.get("stroke")
        assert group.findtext("{*}text") == "A(a)"
        pixels = line.get("points").split()
        def f32(v):
            return struct.unpack("<f", struct.pack("<f", v))[0]
        def project(v, axis, origin, end):
            fraction = (v - data[axis+"-low"]) / (data[axis+"-high"] - data[axis+"-low"])
            return f32(data[origin] + f32((data[end] - data[origin])*f32(fraction)))
        expected = [(project(t * 1e6, "x", "left", "right"), project(y, "y", "bottom", "top"))
                    for t, y in numeric]
        assert pixels == [f"{x:.4f},{y:.4f}" for x, y in expected]
        assert csv_path.read_bytes() == (loc/"series/export-002/counts.csv").read_bytes()
        assert json.loads((exported/"provenance.json").read_text())["rows"] == 1001
    return hashlib.sha256(str(numeric).encode()).hexdigest()


def measure(root, payload, profile, trial):
    name = f"{profile}-{trial}"
    loc = root / name
    loc.mkdir()
    for kind in ("collection", "history"):
        (loc / kind).symlink_to(root / "data" / kind, target_is_directory=True)
    shutil.copytree(root/"data/series", loc/"series")
    shutil.copytree(SRC/"rust/tests/fixtures/sites/replay", loc/"example")
    shutil.copytree(SRC/"sample_inputs/VALIDATE_SUITE/unimolecular_reverse", loc/"long")
    runtime = dict(os.environ, MPLCONFIGDIR=str(root / "matplotlib"), TMPDIR=str(root / "tmp"))
    print(f"Starting {name}", flush=True)
    try:
        elapsed, command, sizes = timed_install(payload[profile], root / f"install-{name}",
                                                 loc, profile, runtime)
        times = {"install": elapsed, **startup(command, runtime, loc)}
        times.update(exercise(command, loc, runtime, profile))
        assert set(times) == EXPECTED[profile], (profile, set(times) ^ EXPECTED[profile])
        fingerprint = check(loc, profile)
        with (RUN/"raw.tsv").open("a") as stream:
            writer = csv.writer(stream, delimiter="\t", lineterminator="\n")
            for task, value in times.items():
                assert value > 0
                row = [FAMILY[task], task, profile, trial, value] + sizes
                writer.writerow(row)
                print("  ", task, f"{value / 1e6:.3f} ms")
        print("PASS", name, "all samples", fingerprint)
        return times, sizes, fingerprint
    finally:
        shutil.copytree(loc, RUN/"trials"/name, ignore=shutil.ignore_patterns(
            "collection", "history", "box_change_protein", "box_bind_protein"))


def main():
    assert len(os.sched_getaffinity(0)) == 4
    (RUN / "raw.tsv").write_text("\t".join(FIELDS)+"\n")
    fingerprints = set()
    with TemporaryDirectory(prefix=f"groove-{os.environ['PBS_JOBID']}-", dir="/tmp") as t:
        root = Path(t)
        (root / "tmp").mkdir()
        payload = collect(root)
        for trial in range(4):
            rotate = trial % len(PROFILES)
            for profile in PROFILES[rotate:] + PROFILES[:rotate]:
                _, _, fingerprint = measure(root, payload, profile, trial)
                fingerprints.add(fingerprint)
    assert len(fingerprints) == 1
    summarize()


def summarize():
    """Derive the report from the immutable raw file including warm-ups."""
    groups = defaultdict(list)
    with (RUN / "raw.tsv").open() as raw:
        reader = csv.DictReader(raw, delimiter="\t")
        assert reader.fieldnames == FIELDS
        for r in reader:
            app, task = r["application"], r["name"]
            assert task in EXPECTED[app] and FAMILY[task] == r["family"]
            values = groups[app, task]
            assert int(r["trial"]) == len(values) and int(r["time_ns"]) > 0
            values.append((int(r["time_ns"]), [int(r[k]) for k in FIELDS[5:]]))
    assert groups.keys() == {(p, op) for p in PROFILES for op in EXPECTED[p]}
    with (RUN/"summary.tsv").open("x") as out:
        writer = csv.writer(out, delimiter="\t", lineterminator="\n")
        writer.writerow(FIELDS[:3] + ["median_ms", "min_ms", "max_ms"] + FIELDS[5:])
        for app, task in sorted(groups, key=lambda v: (FAMILY[v[1]], v[1], v[0])):
            assert len(groups[app, task]) == 4
            values = groups[app, task][1:]
            times = [value / 1e6 for value, _ in values]
            stats = [statistics.median(times), min(times), max(times)]
            medians = list(map(statistics.median, zip(*(size for _, size in values))))
            writer.writerow([FAMILY[task], task, app] + [round(x, 6) for x in stats] + medians)
    print("PASS one warm-up plus three runs each, six families, 1001 matched samples and exact common progress")


if __name__ == "__main__":
    if sys.argv[1:] == ["summarize"]:
        summarize()
    elif sys.argv[1:] == ["readback"]:
        samples = {check(RUN / "trials" / (profile+"-0"), profile) for profile in PROFILES}
        assert len(samples) == 1
        print("PASS archived CSV values, legend and 1001 matching data vertices", samples.pop())
    else:
        assert len(sys.argv) == 1
        main()
