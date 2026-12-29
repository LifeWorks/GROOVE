"""Bounded 0.5.0 / Studio deployment comparison on one PBS host."""
from __future__ import annotations

import csv
import gc
import hashlib
import json
import os
from pathlib import Path
import shutil
import statistics
import subprocess
import sys
import tempfile
from time import perf_counter_ns
from urllib.parse import unquote, urlsplit

RUN = Path.cwd()
SRC = RUN / "source"
VERSIONS = ("0.5.0", "0.6.0")
FIELDS = ("task", "profile", "version", "trial", "elapsed_ns", "stage_ns",
          "install_bytes", "disk_bytes", "dependencies", "offline_bytes", "sha256")
INSTALLS = ("base", "desktop", "movie", "full")


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def measured(operation):
    start = perf_counter_ns()
    value = operation()
    return perf_counter_ns() - start, value


def record(task, profile, version, trial, ns, **info):
    row = dict(task=task, profile=profile, version=version, trial=trial, elapsed_ns=ns, **info)
    with (RUN / "raw.tsv").open("a") as stream:
        csv.DictWriter(stream, FIELDS, delimiter="\t", lineterminator="\n").writerow(row)
    print(task, profile, version, trial, f"{ns / 1.e6:.3f} ms", flush=True)


def data(work, version, trial):
    # In this child the matching full environment supplies the pinned control dependencies.
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from io05_performance import COUNT_REPEATS, collection, groove, native_io, unpack

    assert groove.__version__ == version
    target = work / "inputs"
    if not target.exists():
        target.mkdir()
        unpack(target)
    paths = sorted((target / "series").glob("*/DATA/copy_numbers_time.dat"))
    assert len(paths) == 2 and COUNT_REPEATS == 32
    gc.collect()
    ns, tables = measured(lambda: [native_io.parse_copy_numbers(f)
                                   for _ in range(COUNT_REPEATS) for f in paths])
    fingerprints = []
    for df in tables:
        assert len(df) == 1001
        fingerprints.append(hashlib.sha256(df.to_csv(index=False).encode()).hexdigest())
    assert fingerprints == fingerprints[:2] * 32
    record("counts", "full", version, trial, ns,
           sha256=hashlib.sha256("".join(fingerprints).encode()).hexdigest())
    gc.collect()
    ns, (runs, table) = measured(lambda: collection(groove.Analyzer, target / "collection"))
    assert len(runs) == 1944
    original = SRC / "rust/reports/io05/optimized/round2/end_to_end.csv"
    assert table == original.read_text()
    record("directory", "full", version, trial, ns, sha256=digest(original))


def resolved(version, profile):
    report = RUN / version / (profile + ".json")
    files = [Path(unquote(urlsplit(r["download_info"]["url"]).path))
             for r in json.loads(report.read_text())["install"]]
    app, = [p for p in files if p.name.startswith("groove_nerdss-")]
    assert app.name.startswith("groove_nerdss-" + version)
    return app, sorted(files)


def populate(files, cache):
    cache.mkdir()
    for file in files:
        shutil.copyfile(file, cache / file.name)


def footprint(prefix):
    stats = [file.stat() for file in prefix.rglob("*") if file.is_file() and not file.is_symlink()
             and file.name not in ("install.log", "installed.txt")]
    return sum(s.st_size for s in stats), sum(s.st_blocks for s in stats) * 512


def install(root, cache, profile, version, trial, cold):
    app, files = resolved(version, profile)
    installer = (SRC if version == VERSIONS[1] else RUN / "previous") / "rust/python/install.py"
    mode = "cold" if cold else "local"
    label = f"{version}-{profile}-{mode}-{trial}"
    env = root / "venv"
    local = root / "wheels" if cold else cache
    command = [sys.executable, "-IB", installer, local / app.name, env,
               "--profile", profile, "--wheelhouse", local]
    with (RUN / "logs" / (label + ".log")).open("wb") as stream:
        start = perf_counter_ns()
        if cold:
            populate(files, local)
        staged = perf_counter_ns()
        result = subprocess.run(command, stdout=stream, stderr=subprocess.STDOUT)
        end = perf_counter_ns()
    result.check_returncode()
    shutil.copyfile(env / "installed.txt", RUN / "logs" / (label + ".freeze"))
    shutil.copyfile(env / "install.log", RUN / "logs" / (label + ".pip"))
    assert len((env / "installed.txt").read_text().splitlines()) == len(files)
    size, disk = footprint(env)
    record("install_" + mode, profile, version, trial, end-start,
           stage_ns=staged-start if cold else 0, install_bytes=size, disk_bytes=disk,
           dependencies=len(files)-1, offline_bytes=sum(f.stat().st_size for f in files),
           sha256=digest(app))
    return env / "bin/python"


def alternate(trial):
    return VERSIONS if trial % 2 == 0 else VERSIONS[::-1]


def app_checks(work, interpreters):
    assert len(os.sched_getaffinity(0)) == 1
    assert len(list((RUN / "tutorials").rglob("*.ipynb"))) == 13
    shutil.copytree(RUN / "tutorials", work / "tutorials")
    for trial in range(4):
        for version in alternate(trial):
            for profile in ("base", "full"):
                cmd = [interpreters[version, profile], "-IBc",
                       "import time; start=time.perf_counter_ns(); import groove; "
                       "print(groove.__version__, time.perf_counter_ns()-start)"]
                found, ns = subprocess.check_output(cmd, text=True).strip().split()
                assert found == version
                record("import", profile, version, trial, int(ns))
        gui = {version: [interpreters[version, "desktop"], "-IB", "-m", "groove", "gui"]
               for version in alternate(trial)}
        gui["native"] = [RUN / "bin/groove-studio"]
        for version, command in gui.items():
            env = dict(os.environ, MPLCONFIGDIR=str(work / ("mpl-" + version)))
            output = subprocess.check_output([RUN / "bin/map_time", *command], text=True, env=env,
                                             timeout=80)
            ns = int(output.strip().splitlines()[-1].split("map_ns ")[1])
            record("window", "desktop", version, trial, ns)
        for version in alternate(trial):
            subprocess.run([interpreters[version, "full"], "-IBu", Path(__file__),
                            "data", work, version, str(trial)], check=True)
        cli = [interpreters[VERSIONS[1], "base"], "-IB", "-m", "groove", "migrate", "inspect",
               work / "tutorials", "--json"]
        ns, answer = measured(lambda: subprocess.check_output(cli))
        (RUN / "logs" / f"migrate-{trial}.json").write_bytes(answer)
        doc = json.loads(answer)
        assert len(doc["files"]) == 13 and doc["changed"] == 11
        assert doc["counts"] == {"auto":14, "compat":8, "unsupported":6, "manual":1}
        record("migration", "base", VERSIONS[1], trial, ns,
               sha256=hashlib.sha256(answer).hexdigest())


def paired(work):
    interpreters = {}
    caches = {}
    for profile in INSTALLS:
        for version in VERSIONS:
            _, files = resolved(version, profile)
            cache = work / f"cache-{version}-{profile}"
            populate(files, cache)
            caches[version, profile] = cache
        for trial in range(4):
            for mode in ("cold", "local"):
                for version in alternate(trial):
                    cache = caches[version, profile]
                    if trial == 0 and mode == "local" and profile != "movie":
                        root = work / (version + "-" + profile)
                        root.mkdir()
                        exe = install(root, cache, profile, version, trial, False)
                        interpreters[version, profile] = exe
                    else:
                        with tempfile.TemporaryDirectory(dir=work) as prefix:
                            install(Path(prefix), cache, profile, version, trial, mode == "cold")
    app_checks(work, interpreters)


def summarize():
    rows = list(csv.DictReader((RUN / "raw.tsv").open(), delimiter="\t"))
    groups = sorted({(r["task"], r["profile"]) for r in rows})
    assert len(groups) == 14
    with (RUN / "summary.tsv").open("x") as f:
        w = csv.writer(f, delimiter="\t", lineterminator="\n")
        w.writerow(["task","profile","version","median_ms","min_ms","max_ms","stage_ms",
                    "installed_bytes","disk_bytes","third_party","offline_bytes","vs_050"])
        for task, profile in groups:
            group = [r for r in rows if (r["task"],r["profile"]) == (task,profile)]
            if task in {"counts","directory","migration"}:
                assert len({r["sha256"] for r in group}) == 1
            old = None
            for version in sorted({r["version"] for r in group}):
                items = [r for r in group if r["version"]==version]
                assert [r["trial"] for r in items] == ["0","1","2","3"]
                items = items[1:]
                values = [int(r["elapsed_ns"]) / 1e6 for r in items]
                med = statistics.median(values)
                if version == VERSIONS[0]:
                    old = med
                def field(name):
                    if not items[0][name]:
                        return "-"
                    v = statistics.median(int(r[name]) for r in items)
                    return f"{v / 1e6:.4f}" if name=="stage_ns" else v
                ratio = old/med if old and version != "native" else None
                w.writerow([task,profile,version,f"{med:.4f}",f"{min(values):.4f}",
                            f"{max(values):.4f}",field("stage_ns"),field("install_bytes"),
                            field("disk_bytes"),field("dependencies"),field("offline_bytes"),
                            f"{ratio:.4f}" if ratio else "-"])
    print((RUN / "summary.tsv").read_text())


if __name__ == "__main__":
    if len(sys.argv) == 5 and sys.argv[1] == "data":
        data(Path(sys.argv[2]),sys.argv[3],int(sys.argv[4]))
    else:
        (RUN / "logs").mkdir()
        with (RUN / "raw.tsv").open("x") as f:
            csv.writer(f, delimiter="\t", lineterminator="\n").writerow(FIELDS)
        with tempfile.TemporaryDirectory(dir="/tmp",prefix="groove-studio-") as folder:
            paired(Path(folder))
        summarize()
