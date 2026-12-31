"""Execute the published notebook against a real comparison in a private kernel."""
import json
import os
from pathlib import Path
import sys
import nbformat
from nbclient import NotebookClient

root = Path.cwd()
for name in ("HOME", "JUPYTER_CONFIG_DIR", "JUPYTER_DATA_DIR", "JUPYTER_RUNTIME_DIR", "IPYTHONDIR"):
    workspace = root / "notebook" / name
    workspace.mkdir(parents=True)
    os.environ[name] = str(workspace)
kernels = Path(os.environ["JUPYTER_DATA_DIR"]) / "kernels" / "experiments"
kernels.mkdir(parents=True)
(kernels / "kernel.json").write_text(json.dumps({
    "display_name": "GROOVE", "language": "python",
    "argv": [sys.executable, "-B", "-I", "-m", "ipykernel_launcher", "-f", "{connection_file}"],
}))
doc = nbformat.read(Path(sys.argv[1]), as_version=4)
nbformat.validate(doc)
NotebookClient(doc, kernel_name="experiments", timeout=120,
               resources={"metadata": {"path": str(root)}}).execute()
nbformat.write(doc, "executed-experiments.ipynb")
code = [cell for cell in doc.cells if cell.cell_type == "code"]
assert [cell.execution_count for cell in code] == [1, 2, 3, 4]
assert all(cell.outputs for cell in code)
first = "".join(o.text for o in code[0].outputs)
assert first.count("completed") == 9
assert json.loads(Path("plan.json").read_text())["id"] in first
table = code[1].outputs[0].data["text/html"]
assert all(v in table for v in ("low", "baseline", "high", "difference", "sem", "0.333333"))
slope = "".join(o.text for o in code[2].outputs)
assert "copies / (s^-1)" in slope and "exploratory" in slope
svg = code[3].outputs[0].data["image/svg+xml"]
assert svg.count("data-row=") == 15 and "SEM" in svg
print(first, slope, "PASS isolated kernel, four cells, grouped HTML and 15 SVG observations.")
