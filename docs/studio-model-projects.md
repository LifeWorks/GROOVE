# Move an editable model between computers

[Install Studio](studio-installation.md) · [Editor](studio-model-editor.md) · [Simulation](studio-simulation.md) · [Continue a run](studio-restart.md)

A **model snapshot** holds one checked input, the templates it references,
its input profile and, if you select them, initial coordinates. A single
`.groove.json` file can travel between Studio, the CLI and Python. You can
keep using ordinary `.inp` and `.mol` files. Nothing needs to be converted
to open an existing project.

| What you want to keep | What to carry |
|---|---|
| Editable input for a new experiment | The model snapshot. Record seeds separately. |
| Results, progress, continuation and the saved random stream | The entire numbered run directory, its parent segments and native checkpoint. See [Restart](studio-restart.md). |
| A previously exported ioNERDSS System | Its original registry JSON. See [reading records](#read-existing-system-records). |
| The selected files in a working directory | The optional `.groove-studio.json` settings file alongside those files. |

## Save and reopen a draft

1. In a fresh desktop installation choose **Open example model**, or browse to
   `examples/replay/model.inp`. Use a writable work folder outside the installation
   for the two destinations below.
2. On **Model → Parameters**, change `nItr` from 5 to 7. Press Enter and
   **Check input** (F4). Expect one type, one reaction and last step 6.
   The check validates the input. It cannot predict whether a run will finish.
3. Choose **Snapshot…** (Alt+J). Select `examples/replay/coords.txt` under
   **Initial coordinates**. Give the new file a name such as
   `model.groove.json` and click **Save snapshot**. Studio saves the current
   input text and reads referenced templates from disk. The draft remains
   unsaved in the original input. Undo this example edit to leave it intact.

![A checked draft with initial coordinates in the save dialog](../rust/reports/studio09/launch/save-snapshot.png)

4. Copy only the JSON to the other computer. Choose **Open…** (Ctrl+O),
   select the JSON and review its input profile, last step and three files.
   Select a **new** destination and choose **Restore and open**. Studio
   records the restored input, coordinates and profile in local settings.
5. Press F4, then **Geometry** (Alt+G) to inspect template A. Select site
   `c`. Its offset from the center is `(−1.515335, 0.333180, 0.701461) nm`.
6. Open **Simulation**, check the restored coordinates and choose a single
   experiment with seed `123` (Alt+S). Preview with F8 and start with F9.
   In **Results**, the seven values of `A(c)` should be `3, 2, 3, 2, 3, 2, 3`,
   ending at `1.8e-6 s`. Open **3D** (Alt+7) to inspect recorded positions.
   These values apply to this specific example and seed.

![A restored model waiting for a new destination](../rust/reports/studio09/launch/restore-snapshot.png)

![The restored model in the native simulation preview](../rust/reports/studio09/snapshot/snapshot-run.png)

![Seven saved observations in the restored run](../rust/reports/studio09/snapshot/snapshot-result.png)

## Inspect a template

Drag to rotate, right-drag to pan, scroll to zoom and double-click to fit.
The side panel shows coordinates in nanometers, distance from the center
and available state labels. Solid lines are template bonds. Dashed guides
show offsets. **Open template** follows the selected `.mol` file where
**Edit selected offset** edits its three components. Both use Alt+E.
Save a checked copy before switching files. To use a saved copy in a model,
ensure the input points to it, then check the input again. A template
shows the local coordinate system. Only the [trajectory viewer](studio-trajectory.md)
shows the simulated positions and recorded contacts.

![Template A in local coordinates, with the selected site and offsets](../rust/reports/studio09/editor/template.png)

## Terminal equivalent

Use a new writable copy of the extracted Linux desktop directory.
These commands also work in Fish. Only the last command needs a display.
For a serial installation select the matching executable and paths to
your own input directory. The input profile travels in the snapshot.
When packing a NERDSS 1.4 input, select `--nerdss-1.4` on the pack command.

```sh
bin/groove model pack examples/replay/model.inp --coordinates examples/replay/coords.txt --out portable.json
bin/groove model summary portable.json
bin/groove model edit portable.json --section parameters --set nItr=7 --out longer.json
bin/groove model unpack longer.json --out restored
bin/groove check restored/model.inp
bin/groove studio --geometry restored/model.inp --check-display
```

The last command reports the loaded site and window size, then closes.
Omit `--check-display` to keep the editor open. Use `--file A.mol` on
`model edit` to target a template instead of the main input. For a CLI run
choose the recorded profile and coordinates explicitly after extraction.
Each output must be new.

## Python equivalent

Use [the base wheel](python-installation.md) in a fresh directory with the
same `examples/replay` folder. The project is immutable. An edit returns
a newly checked project. The original and longer experiment can coexist.

```python
from groove import ModelProject

original = ModelProject("examples/replay/model.inp", coordinates="examples/replay/coords.txt")
original.save("python.json")
assert ModelProject.open("python.json").files == original.files
edited = original.edit("nItr", "7", section="parameters")
assert original.last_iteration == 4 and edited.last_iteration == 6
assert edited.geometry[0]["sites"][0]["name"] == "c"
print(edited.export("restored-python"))
```

## Read existing System records

Use `groove.SystemRecords.from_json(path)` for a read-only view of an
ioNERDSS 2.2.5 System archive, with or without the optional provider.
`to_dict()` returns a copy and `to_json(new_path)` writes a new file.
Names and recorded references must resolve unambiguously. The loader
reports incomplete or conflicting links. It cannot reconstruct information
omitted by the original writer.

`groove.load_system(path)` and `groove.system_from_dict(data)` select a
record view in the base installation and the upstream classes with the
pinned `compat` extra. Use that extra for upstream methods and exporters.
Use `ModelProject.open` for GROOVE model snapshots.

## When transfer fails

Check that the main input is a single UTF-8 `.inp` file and the referenced
templates are readable under its folder. Keep relative paths and portable,
distinct names. Rename conflicting files before packing, including names
that differ only in ASCII letter case. Use a fresh output file or folder.
GROOVE preserves comments and numeric text when moving files. Unknown
snapshot formats, unresolved template references and unsupported fields
are reported. Retain your original input and any run history separately.
