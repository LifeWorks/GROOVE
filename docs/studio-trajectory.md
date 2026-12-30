# Inspect a saved trajectory in 3D

[Desktop installation](studio-installation.md) · [Results](studio-results.md) · [Shortcuts](studio-keyboard-shortcuts.md) · [Movie export](visualization.md#movies-on-a-compute-node)

Use [Model → Geometry](studio-model-projects.md#inspect-a-template) for
local site offsets before a run. Use the steps below for recorded positions.

Open **GROOVE Studio** from the Linux native desktop package. Select a run
in **Results** and click **3D…** or press **Alt+7**. You can also select the
**3D** tab first and use **Open…**. Reading an existing run needs no
new simulation, Python, Qt, MPI or ioNERDSS.

![Selected run in Results with the 3D button](../rust/reports/studio08/guide/results.png)

## Follow a binding event

Use the unedited `examples/replay` model from the desktop package.
Work in a separate writable directory. If you already have results,
skip ahead to [reading your own data](#read-your-own-data).

1. [Open a copy of the model](studio-tutorial.md#1--make-a-working-copy).
   Keep `nItr = 5` and the 0.3 µs step. Choose **Configure run**.
2. Select `coords.txt`, one replica and **First seed** `123`. Choose a new
   `replay-3d` output directory. Set **Absolute final step** to `1`.
   **Preview** the run and click **Start**.
3. Use **Continue…** with the native checkpoint and an absolute final
   step of `4`. Name the segment `finish`, preview and start it.
   Select `replay-3d/1/finish` in Results, open **3D** and keep
   **Follow restarts** enabled. Use the actual segment rather than a
   joined table directory.
4. Select **PDB**. There are five saved frames across the two parts.
   Press **Home**, then **Right**. The time should be **0.3 µs**.
   Click a molecule near a contact. Under **Inspect**, follow the
   recorded site link to its partner and choose **Fit group**.
   At this step the recorded complex contains two A molecules.
   The third A is separate.

![Site, group and partner at step 1](../rust/reports/studio08/guide/inspector.png)

5. Open **Export** inside the 3D view. Select **Complex** and an unused
   folder, then **Export frame**. Expect six coordinate rows, comprising
   two centers and four sites. The figure uses the visible scene.
   To hide monomers in the figure, use **Display → In a complex** before
   choosing a member.

![Export settings for a selected complex](../rust/reports/studio08/guide/group.png)

6. Click near 0.9 µs on the copy-number plot. It selects **step 3**.
   The PDB shows membership, but this step has no explicit site-pair
   record. Studio does not carry the step 1 edge forward. Compare with
   step 2, where the stored list was empty.

![Seeking by the recorded count series](../rust/reports/studio08/guide/counts.png)

### Optional terminal route

In Bash, start in a fresh extracted desktop directory. This writes
`replay-3d` beside the installation. Use a workstation for local runs
or a [PBS job](kodiak.md) on Kodiak.

```bash
set -eu
(
    cd examples/replay
    ../../bin/groove batch start model.inp -c coords.txt --seed 123 --until 1 --out ../../../replay-3d
)
bin/groove batch resume ../replay-3d --name finish
```

On a workstation with a display, open the resulting continuation.
The same command works in Bash and Fish.

```sh
bin/groove studio --native --trajectory ../replay-3d/1/finish
```

## Read your own data

Keep the numbered run, its staged model and `.mol` files, `run.json`
and `DATA` together. For a continuation, keep its parent runs too.
After a cluster run, copy the saved tree to the desktop. A single
replica is the input. Independent replicas have separate time axes.

| Input | What the viewer uses |
|---|---|
| Run or `DATA` folder | Numbered `PDB/*.pdb` snapshots first, otherwise `trajectory.xyz`. Switch formats at the top. |
| Numbered GROOVE PDB | The selected iteration in a saved run or an individual frame. Coordinates are recentered in nm. These are simulation snapshots, not general structure files. |
| Saved XYZ | Centers and sites in recorded order. Provide the matching model for template names, site order and the clock. |
| `copy_numbers_time.dat` | A linked trace when the input clock and count records are available. |
| `COMPLEXES/<step>.json` | Explicit groups and site pairs at that iteration, subject to a unique match. |
| Native `restart.rsdat` | Matching endpoint IDs, site states and pairs when coordinates, model, step and membership agree. |

Use **Model…** to choose the matching input for a standalone file.
Without a usable clock Studio shows iterations throughout a linked
history and exports null time. Restore each staged model or turn off
**Follow restarts** to view a complete segment alone. A cell dimension
wider than the native nine-column field requires the exact matching input. If multiple inputs or incompatible segment boundaries prevent
a reliable selection, choose the correct model or open one segment.
**Refresh** rebuilds the index after files arrive. Use **Follow restarts**
only for a linked native history. A verified overlap appears once.

The equivalent optional command arguments are `--model FILE.inp`,
`--pdb` or `--xyz`, `--segment` to open just the requested part, and
`--out NEW_FOLDER` to prefill an export destination. Opening a dataset
does not write an export.

## Move through the trajectory

| Control | Result |
|---|---|
| Space, Play or Pause | Advance by recorded frame. Adjust fps or enable Loop for repeated playback. |
| Left, Right, Home, End or slider | Step or jump through available frames, including gaps. |
| Copy-number selector and plot | Pick a stored field. Click to seek the nearest saved frame. A tie selects the earlier frame. |
| Drag, Shift-drag or right-drag, wheel | Rotate, pan or zoom around the pointer. Double-click to fit visible molecules. |
| XY, XZ, YZ, Cell, Reset | Choose a standard view, show the cell extent or return to the initial framing. |
| Display | Toggle sites, bond lines or boundaries. Change species colors and symbol sizes. Use **Only** for one type and **Show all** to clear filters. |
| Inspect | Pick a visible molecule or choose its row. Inspect coordinates, group size, composition and recorded site partners. |

The frame label uses the original iteration and physical time in µs.
The count label gives the closest measured count **and its own time**.
A count can be sampled at a different cadence from the coordinates.
For long traces the **Display sampled** notice denotes a compact plot.
Seeking still uses the saved times. Playback speed changes wall-clock
presentation only. Studio does not interpolate positions or counts.

![A single species selected from a 32,768-molecule run](../rust/reports/studio08/guide/species.png)

## Interpret a selection

- Markers show centers and sites. Their on-screen sizes are adjustable
  symbols. Use the scale bar and coordinate export for distances.
- A PDB group can identify members without identifying bonded sites.
  **No bond data** means that the site pairs are unknown. **Bonds hidden**
  means that the display is off. **0 bonds shown** can also result from
  a filter. Inspect the full-frame record before concluding that a bond is absent.
- Group and row numbers belong to a frame. Changing frames clears the
  selected row. Recorded IDs and state labels appear only when supported
  by the corresponding checkpoint. A state filter can have no matches
  in an earlier frame with no recorded labels.
- A saved contact is evidence only for its own frame. No distance cutoff
  or nearest-neighbor guess creates a link.

![A state selection with seven matching molecules](../rust/reports/studio08/guide/phosphorylated.png)

The state filter and the copy-number field are independent. In this
example, seven molecules have `ser~P` at 1 µs. The plot still shows
`A(ser~U)`, which has five. Select `A(ser~P)` in the plot to compare
the filtered scene against the corresponding recorded count.

## Save a figure and coordinates

Press **Alt+E** in 3D. Choose 1400, 2400 or 3200 pixels wide. Select
**Visible**, **Selected**, **Complex** or **All** for the CSV. Complex
and All can include hidden molecules. Choose a new directory for each
export, then click **Export frame** or press **F7**. The command preserves
existing folders.

| File | Contents |
|---|---|
| `frame.png` | Scene rendered at the requested resolution with step, available time, counts and scale bar. |
| `coordinates.csv` | Original coordinate precision in nm relative to the cell center, row, molecule type, site, and recorded group, ID and state where available. |
| `view.json` | Source paths, step, segment, model, dimensions, camera, display settings, CSV row IDs, `bond_data_recorded`, explicit pairs for the full frame and any warnings. |

[Open the exported example figure](../rust/reports/studio08/guide/frame.png).
The JSON describes the view for inspection. Keep the source files and
the export together. Use [2D export](studio-export.md) for vector plots
and [optional visualization tools](visualization.md) for movie encoding.
