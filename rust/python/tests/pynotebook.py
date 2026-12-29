"""Execute the user notebook in its own kernel without any user setup."""
import base64
from io import BytesIO
import json
import os
from pathlib import Path
import sys

import nbformat
from nbclient import NotebookClient
from PIL import Image

here = Path.cwd()
resources = here / "jupyter"
for name in ("HOME", "JUPYTER_CONFIG_DIR", "JUPYTER_DATA_DIR", "JUPYTER_RUNTIME_DIR", "IPYTHONDIR"):
    path = resources / name
    path.mkdir(parents=True)
    os.environ[name] = str(path)
os.environ.pop("GROOVE_EXAMPLE_DATA", None)
kernels = resources / "JUPYTER_DATA_DIR/kernels/groove-05"
kernels.mkdir(parents=True)
(kernels / "kernel.json").write_text(json.dumps({
    "display_name": "GROOVE test", "language": "python",
    "argv": [sys.executable, "-B", "-I", "-m", "ipykernel_launcher", "-f", "{connection_file}"],
}))
directory = Path(os.environ.get("GROOVE_NOTEBOOK_DIR", "source/docs/examples")).resolve()
doc = nbformat.read(directory / "analysis.ipynb", as_version=4)
nbformat.validate(doc)
NotebookClient(doc, kernel_name="groove-05", timeout=120,
               resources={"metadata": {"path": str(directory)}}).execute()
nbformat.write(doc, "executed.ipynb")
code = [cell for cell in doc.cells if cell.cell_type == "code"]
assert len(code) == 5 and [cell.execution_count for cell in code] == list(range(1, 6))
outputs = [out for cell in code for out in cell.outputs]
stream = "".join(out.get("text", "") for out in outputs)
assert "Five observations conserve three constituents" in stream
assert "Matrix shape (20, 20)" in stream and "Expected selection error" in stream
assert sum("text/html" in out.get("data", {}) for out in outputs) >= 2
png, = [out.data["image/png"] for out in outputs if "image/png" in out.get("data", {})]
raw = base64.b64decode(png)
image = Image.open(BytesIO(raw)).convert("RGB")
assert image.size == (900, 300)
assert len(set(image.getdata())) > 50
Path("notebook.png").write_bytes(raw)
print(stream.strip())
print("PASS isolated kernel, 5 cells, two tables, 900x300 PNG, missing-run exception")
