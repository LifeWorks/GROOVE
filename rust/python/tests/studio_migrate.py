"""Exercise the installed migration assistant. No upstream notebook is executed."""
import ast
import csv
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import sys

from groove.migrate import plan
from groove.migrate.routes import mapping, PROFILES

HERE = Path.cwd()
ROOT = Path(__file__).resolve().parents[3]
CLI = os.environ["GROOVE_TEST_EXECUTABLE"]
assert importlib.util.find_spec("ionerdss") is None


def invoke(*args, cwd=HERE, ok=True):
    proc = subprocess.run([CLI, "migrate", *args], cwd=cwd, text=True, capture_output=True)
    assert (proc.returncode == 0) == ok, (args, proc.stderr, proc.stdout[:300])
    return proc.stdout


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def assert_data_preserved(original, edited):
    old, new = (json.loads(path.read_bytes()) for path in (original, edited))
    for a, b in zip(old["cells"], new["cells"], strict=True):
        if a["cell_type"] == "code":
            assert type(a["source"]) is type(b["source"])
            if a["source"] != b["source"]:
                def body(cell):
                    tree = ast.parse("".join(cell["source"]))
                    for node in ast.walk(tree):
                        if isinstance(node, ast.ImportFrom):
                            node.module = None
                        if isinstance(node, ast.alias):
                            node.name = "_"
                            node.asname = None
                    return ast.dump(tree)
                assert body(a) == body(b)
            b["source"] = a["source"]
    assert old == new


def cases():
    assert len(PROFILES) == 16
    with (ROOT / "rust/reports/io05/audit/exports.tsv").open() as f:
        assert set(PROFILES) == {x["public_name"] for x in csv.DictReader(f, delimiter="\t")}
    with open("api.tsv", "w") as f:
        csv.writer(f, delimiter="\t", lineterminator="\n").writerows(mapping())
    folder = HERE / "static project"
    folder.mkdir()
    old = folder / "example.py"
    script = (
        '# coding: latin-1\r\n"""from ionerdss import System"""\r\n'
        'x = "é"; import ionerdss, os  # import ionerdss\r\n'
        'from ionerdss.analysis import (\r\n  Analyzer as A,  # keep\r\n  SimulationData,\r\n)\r\n'
        'import ionerdss as i\r\n'
        's = i.Simulation("é")\r\n'
        'a = ionerdss.Analyzer(".")\r\n'
        's.run_restart_simulations(seed=123, time=1.2345e-6)\r\n'
        'raise AssertionError("Do not run this script")\r\n')
    old.write_bytes(script.encode("latin-1"))
    (folder / "groove.py").write_text('raise AssertionError("do not import")\n')
    new = HERE / "converted.py"
    assert "Would change 1" in invoke(old.name, cwd=folder)
    preview = json.loads(invoke("inspect", old, "--json", cwd=folder))
    assert preview["counts"]["auto"] == 3 and not preview["written"]
    assert set(preview["warnings"]) >= {"restart", "seeds", "transition", "clock", "types"}
    assert json.loads(invoke("report", old, "--json")) == preview
    assert json.loads(invoke("check", old, "--json", ok=False)) == preview
    invoke("convert", old, ok=False)
    invoke("inspect", old, "--out", new, ok=False)
    assert not new.exists()
    invoke("convert", old, "--out", new)
    invoke("convert", old, "--out", new, ok=False)
    invoke("convert", folder, "--out", folder / "child", ok=False)
    assert old.read_bytes() == script.encode("latin-1")
    expected = script.replace("import ionerdss,", "import groove as ionerdss,").replace(
        "ionerdss.analysis", "groove.analysis").replace("import ionerdss as i", "import groove as i")
    assert new.read_bytes() == expected.encode("latin-1")
    invoke("check", new)
    assert plan(new)["changed"] == 0
    awkward = HERE / "review.py"
    awkward.write_text('from ionerdss import System as S\nfrom ionerdss import *\n'
                       'from ionerdss import Analyzer, private\n'
                       'import ionerdss as q\ngetattr(q, "System")\n'
                       'x = __import__("ionerdss")\nimport ionerdss.model\n'
                       'x = S.from_json("model.json")\n')
    partial = HERE / "partial.py"
    r = plan(awkward, partial)
    assert r["counts"] == {"auto": 0, "compat": 1, "manual": 3, "unsupported": 2}, r
    assert {"json", "provider"} <= r["warnings"].keys()
    assert partial.read_text() == awkward.read_text().replace("from ionerdss import System",
                                                                "from groove import System")
    assert not plan(partial)["changed"]
    tests = HERE / "manifest"
    tests.mkdir()
    (tests / "read.py").write_text("from ionerdss.analysis.io.loader import DataLoader\n")
    (tests / "skip.py").symlink_to(old)
    text = 'numpy>=1.24\nioNERDSS == 2.2.5 ; python_version >= "3.10"  # keep\n'
    (tests / "requirements.txt").write_text(text)
    toml = ('[project]\nname = "project"\ndependencies = ["ionerdss==2.2.5", "numpy"] # keep\n'
            '[project.optional-dependencies]\nother = [\n  "ioNERDSS",\n]\n')
    (tests / "pyproject.toml").write_text(toml)
    dst = HERE / "new manifest"
    report = plan(tests, dst)
    assert len(report["files"]) == report["changed"] == 3
    assert not (dst / "skip.py").exists()
    dep = "groove-nerdss[analysis]==0.9.0"
    assert (dst / "requirements.txt").read_text() == text.replace("ioNERDSS == 2.2.5", dep)
    assert (dst / "pyproject.toml").read_text() == toml.replace("ionerdss==2.2.5", dep).replace(
        "ioNERDSS", dep)
    assert not plan(dst)["changed"]
    (tests / "pyproject.toml").write_text(toml + '# "ioNERDSS"\n')
    (tests / "requirements.txt").write_text("ioNERDSS==1.4\n")
    assert plan(tests)["counts"]["manual"] == 2
    print("PASS aliases, comments, CRLF, Latin-1, hidden imports, source isolation, profiles and TOML")


def tutorials():
    folder = HERE / "tutorials"
    migrated = HERE / "converted tutorials"
    second = HERE / "second pass"
    with (ROOT / "rust/reports/io05/audit/tutorials.tsv").open() as f:
        oracle = list(csv.DictReader(f, delimiter="\t"))
    assert len(oracle) == 13
    report = json.loads(invoke("convert", folder, "--out", migrated, "--json"))
    (HERE / "tutorials.json").write_text(json.dumps(report, indent=2) + "\n")
    files = {f["path"]: f for f in report["files"] if f["path"].endswith(".ipynb")}
    assert len(files) == 13
    assert not plan(migrated, second)["changed"]
    with open("tutorials.tsv", "w") as stream:
        writer = csv.writer(stream, delimiter="\t", lineterminator="\n")
        kinds = list(report["counts"])
        writer.writerow(["path", "cells", "changed", *kinds, "original_sha256", "copy_sha256"])
        for row in oracle:
            source = Path(row["path"])
            name = source.relative_to("tutorials")
            new = migrated / name
            assert digest(source) == row["sha256"]
            assert_data_preserved(source, new)
            assert new.read_bytes() == (second / name).read_bytes()
            item = files[name.as_posix()]
            assert int(row["code_cells"]) == item["code_cells"]
            events = [e["kind"] for e in item["events"]]
            writer.writerow([name, item["code_cells"], int(item["changed"]),
                             *(events.count(k) for k in kinds), digest(source), digest(new)])
    print("PASS static analysis of 13 pinned tutorials, notebook contents and second pass",
          report["counts"])


def template():
    source = ROOT / "docs/migration-examples"
    copy = HERE / "trusted-copy"
    invoke("convert", source, "--out", copy)
    assert (copy / "requirements.txt").read_text().splitlines()[-1] == "groove-nerdss[notebook]==0.9.0"
    assert_data_preserved(source / "counts.ipynb", copy / "counts.ipynb")
    assert plan(copy)["changed"] == 0
    print("PASS trusted example static migration")


cases()
tutorials()
template()
