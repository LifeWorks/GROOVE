# Models and input files

Use a saved input or model JSON as the baseline of a [parameter study](experiments.md#supported-parameters). Every variant derives from the same unmodified snapshot.

[GROOVE Studio](README.md#groove-studio) · [Installation](getting-started.md)

A simulation starts with an input file and the corresponding molecule
templates. Keep their names and relative locations together. The serial
program includes a text editor and a validator. The optional Python wheel
provides `Simulation` without the original package. Use its `compat`
profile for the upstream object-model interface. The [native editor](studio-model-editor.md)
checks drafts, shows a change summary and saves a new copy. Recheck
templates after moving a [project](studio-projects.md).

## Carry a model to another installation

[Save a model snapshot](studio-model-projects.md) to include exact input
text, relative templates, initial coordinates if selected, and the profile.
Use the same snapshot with `groove model`, native Studio or the base wheel.
Keep a [checkpoint](studio-restart.md) to resume a run.

## Inspect before running

In a fresh copy of the [replay fixture](../rust/tests/fixtures/sites/replay/)
these commands work in Bash and Fish. The new file stays alongside the
original and resolves the same template.

```bash
groove model show --json model.inp > model.json
groove model edit model.inp --set nItr=7 --out longer.inp
groove check longer.inp
```

The JSON inventory includes section, line, reaction and field value. It
describes the text, distinct from a complete ioNERDSS System archive.
The checker reports last iteration 6 for seven iterations starting at 0.
Use `--section` or `--reaction` to distinguish repeated field names.
The editor preserves comments and unrelated fields. `--in-place` is
explicit. Use a new file to preserve the source. Both sphere parameters
must be present if replacing a box. See [the editor tests](../rust/reports/io05/workspace/).

## Python models

Use [SystemRecords](studio-model-projects.md#read-existing-system-records)
in the base wheel to inspect a saved registry without the provider.
The [optional compatibility installation](python-installation.md) supplies
the pinned object and exporter classes. The following lines use the
[verified cube example](../rust/python/tests/pyobjects.py). Use a fresh
working directory on a compute node.

```python
from pathlib import Path
import groove as g

cube, rules = g.build_system_from_plat("cube", 10., 1., output_dir="cube")
cube.to_json("cube.json")
restored = g.load_system("cube.json")
assert restored.validate_system() == {"errors": [], "warnings": []}
assert g.check_model(Path("cube/nerdss_files/parms.inp")) == 99999
```

For a previously exported dictionary use `g.system_from_dict`. Keep the
original JSON. The pinned upstream class method `System.from_json`
can fail or lose identifiers and coordinates. GROOVE reconstructs typed
references from the actual serialized names. It cannot recover information
the writer omitted, such as an ambiguous matching between several
indistinguishable links or object properties outside the saved registries.

For supported local structure files the optional builder returns an upstream
System. Check the exported input with `g.check_model` before launching it.
A successful import alone does not imply a runnable model. For example, a
template with only a center and no sites is unsupported. Use the original
files to inspect the data. Choose a scientifically appropriate model before
running. See [the local file and alignment checks](../rust/reports/io05/objects/)
and [the input guide](input.md).
