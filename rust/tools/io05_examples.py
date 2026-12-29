"""Run the literal workflow guide blocks on the packaged replay, outside the source tree."""
from argparse import ArgumentParser
import csv
import json
from pathlib import Path
import re
import shutil
import subprocess
import sys
import xml.etree.ElementTree as ET


def blocks(page, language):
    content = (docs / (page + ".md")).read_text()
    return re.findall(r"^`{3}" + language + r"\n(.+?)^`{3}$", content, re.M | re.S)


def shell(code, here, name="bash"):
    # Each line in the workflow guides is an independent invocation.
    for line in code.splitlines():
        if line.strip():
            cmd = ["fish", "--no-config"] if name == "fish" else ["bash", "--noprofile", "--norc"]
            subprocess.run([*cmd, "-c", line], cwd=here, check=True)


def python(code, here):
    subprocess.run([sys.executable, "-IB", "-c", code], cwd=here, check=True)


def fresh(name):
    folder = Path.cwd() / name
    shutil.copytree(source / "rust/tests/fixtures/sites/replay", folder)
    return folder


def read_counts(root):
    with (root / "counts.csv").open() as f:
        return [int(row["A(c)"]) for row in csv.DictReader(f)]


def compare_trees(first, second):
    def files(root):
        return {p.relative_to(root): p.read_bytes() for p in root.rglob("*") if p.is_file()}
    assert files(first) == files(second)


def native():
    for name in ("bash", "fish"):
        cli = fresh("cli-" + name)
        shell(blocks("cli-reference", "bash")[0], cli, name)
        assert read_counts(cli) == [3, 2, 3, 2, 3]
        chart = cli / "counts.svg"
        assert len(ET.parse(chart).findall(".//{http://www.w3.org/2000/svg}circle")) == 5
        chart.rename(cli / "first.svg")
        shell(blocks("visualization", "bash")[0], cli, name)
        assert chart.read_bytes() == (cli / "first.svg").read_bytes()
        model = fresh("model-" + name)
        shell(blocks("modeling", "bash")[0], model, name)
        assert json.loads((model / "model.json").read_text())["kind"] == "inp"
        assert (model / "longer.inp").read_bytes() == (cli / "longer.inp").read_bytes()
        batch = fresh("resume-" + name)
        shell(blocks("reproducibility", "bash")[0], batch, name)
        assert len(json.loads((batch / "records.json").read_text())) == 4
        run = fresh("analysis-" + name)
        shell(blocks("analysis", "bash")[0], run, name)
        assert read_counts(run) == read_counts(cli)
        for report in ("sizes", "lifetimes", "transitions", "ensemble"):
            assert (run / (report + ".csv")).stat().st_size
        for i in ("1", "2"):
            assert ((batch / "split" / i / "finish/DATA/restart.rsdat").read_bytes()
                    == (run / "replicas" / i / "DATA/restart.rsdat").read_bytes())
        print("PASS", name, "model, validation, CLI, SVG, split restart and all analysis exports")
    compare_trees(Path("analysis-bash/replicas/1/DATA"), Path("analysis-fish/replicas/1/DATA"))
    compare_trees(Path("analysis-bash/replicas/2/DATA"), Path("analysis-fish/replicas/2/DATA"))


def scientific():
    import pandas as pd

    run = Path.cwd() / "analysis-bash"
    for block in blocks("python-api", "python"):
        python(block, run)
    for i in ("1", "2"):
        assert ((run / "python-runs" / i / "finish/DATA/restart.rsdat").read_bytes()
                == (run / "replicas" / i / "DATA/restart.rsdat").read_bytes())
    pd.testing.assert_frame_equal(pd.read_csv(run / "estimates.csv"),
                                  pd.read_csv(run / "ensemble.csv"), check_exact=True)
    python(blocks("modeling", "python")[0], fresh("objects"))
    print("PASS Python model, typed tables, seed identity, ensemble and native continuation")


def installed():
    # Place the extracted Python distribution immediately below the installation
    # test directory. Its ../packages and ../wheelhouse are prepared by PBS.
    base, lab, replay, rebuild = blocks("python-installation", "bash")
    assert "build-wheel.sh" in rebuild
    for script in (base, lab, replay):
        shell(script, source)
    shell(blocks("python-installation", "fish")[0], source, "fish")
    for index in ("1", "2"):
        path = Path("nerdss_output") / index / "DATA"
        compare_trees(source.parent / "run-from-bash" / path, source.parent / "run-from-fish" / path)
        compare_trees(source.parent / "run-from-bash" / path, Path("analysis-bash/replicas") / index / "DATA")
    print("PASS base and standalone notebook installs, Bash and Fish Python launch examples")


def media():
    output = fresh("media-guides")
    shell(blocks("visualization", "bash")[1], output)
    python(blocks("visualization", "python")[0], output)
    doc = json.loads((output / "text.simularium").read_text())
    assert doc["trajectoryInfo"]["totalSteps"] == 5
    for name in ("binary.simularium", "movie.gif", "movie.mp4"):
        assert (output / name).stat().st_size
    print("PASS visualization examples with five frames, both sources and both exchange formats")


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("--installation", action="store_true")
    parser.add_argument("--media", action="store_true")
    args = parser.parse_args()
    source = args.source.resolve()
    docs = source / "docs"
    native()
    scientific()
    if args.installation:
        installed()
    if args.media:
        media()
