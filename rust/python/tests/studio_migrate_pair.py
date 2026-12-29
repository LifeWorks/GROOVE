"""Execute only the two fixed GROOVE examples and their inspected edits."""
import gzip
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import sys

import nbformat
from nbclient import NotebookClient

ROOT = Path(__file__).resolve().parents[3]
CONTROL = Path(os.environ["STUDIO_BASELINE"]) / "full/bin/python"
EXP = Path.cwd()
DATA = EXP / "sample"
JUPYTER = EXP / "kernel-home"
assert importlib.util.find_spec("ionerdss") is None
for var in ("JUPYTER_CONFIG_DIR", "JUPYTER_DATA_DIR", "JUPYTER_RUNTIME_DIR", "IPYTHONDIR"):
    path = JUPYTER / var
    path.mkdir(parents=True)
    os.environ[var] = str(path)

result = DATA / "one/DATA"
result.mkdir(parents=True)
for item in (ROOT / "rust/tests/fixtures/io05/one/DATA").glob("*.gz"):
    (result / item.stem).write_bytes(gzip.decompress(item.read_bytes()))

examples = ROOT / "docs/migration-examples"
copy = EXP / "trusted-copy"
old_py = (examples / "read_counts.py").read_bytes()
assert (copy / "read_counts.py").read_bytes() == old_py.replace(b"from ionerdss import Analyzer",
                                                               b"from groove import Analyzer", 1)
old_doc = nbformat.read(examples / "counts.ipynb", as_version=4)
old_doc.cells[1].source = old_doc.cells[1].source.replace("from ionerdss", "from groove", 1)
assert old_doc == nbformat.read(copy / "counts.ipynb", as_version=4)

expected = dict(time=[0, 3.e-7, 6.e-7, 9.e-7, 1.2e-6], counts=[3, 1, 3, 1, 3],
                copies=[3, 2, 3, 2, 3])
pairs = {}
for label, folder, exe in [("original", examples, CONTROL), ("migrated", copy, sys.executable)]:
    text = subprocess.check_output([exe, "-IB", folder / "read_counts.py"], cwd=DATA, text=True)
    (EXP / f"{label}.out").write_text(text)
    pairs[label + "_script"] = json.loads(text.strip().splitlines()[-1])
    kernel = JUPYTER / "JUPYTER_DATA_DIR/kernels" / label
    kernel.mkdir(parents=True)
    (kernel / "kernel.json").write_text(json.dumps({
        "display_name": "Controlled " + label, "language": "python",
        "argv": [str(exe), "-IB", "-m", "ipykernel_launcher", "-f", "{connection_file}"],
    }))
    doc = nbformat.read(folder / "counts.ipynb", as_version=4)
    nbformat.validate(doc)
    NotebookClient(doc, kernel_name=label, timeout=90,
                   resources={"metadata": {"path": str(DATA)}}).execute()
    nbformat.write(doc, EXP / f"{label}.executed.ipynb")
    text = "".join(o["text"] for o in doc.cells[-1].outputs if o.get("name") == "stdout")
    pairs[label + "_notebook"] = json.loads(text.strip().splitlines()[-1])
(EXP / "comparison.json").write_text(json.dumps(pairs, indent=2) + "\n")
assert all(value == expected for value in pairs.values()), pairs
print("PASS exact times, composition series and copies for scripts and two real kernels")
