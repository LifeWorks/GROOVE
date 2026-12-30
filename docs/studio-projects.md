# Projects and saved work

[Transfer a checked input with its templates](studio-model-projects.md) or [continue a saved run](studio-restart.md).

[Desktop guide](studio.md) · [Model editor](studio-model-editor.md) · [Tutorial](studio-tutorial.md)

A project is a directory. Existing NERDSS decks, templates, GROOVE run
trees and result folders keep their familiar names. Opening a folder
does not start a simulation, move files or convert the data.

## Open a folder or an input

* On the welcome page, use **Browse…** or type a path and choose
  **Open project**. Elsewhere use **Open…** or Ctrl+O. Drop a file or
  directory on the window if your desktop supports it.
* Select an `.inp` for a direct route to the editor. A `.mol` opens
  the template itself. Put each referenced molecule file where the
  model expects it. Seeing a template in the tree does not establish
  that the input parser will resolve it.
* Select the parent of numbered experiments to compare them. A single
  run or its `DATA` folder also opens existing results. Select a CSV
  to inspect numerical output. Use **Refresh** or F5 after files change.
* Use **New directory…** or Ctrl+N for an empty project. Copy existing
  model files into it with the file manager and refresh. Use the optional
  Tk window if you need the original guided input generator.

![Project with original inputs](../rust/reports/studio07/screenshots/project.png)

The navigation panel lists model files, historical runs and saved tables.
Select a run to inspect it. The status and optional activity panel
at the bottom show work in progress and messages. Resize or hide panels
to give more space to a wide table. Hover shortened labels for the path.
A scan searches up to five levels. Open a closer parent for deeper trees.
A missing or incomplete file can produce a diagnostic without removing
other results. Cancel an active read to keep working with the current view.

## Retain a project choice

**Project → Save project settings… → Save settings** writes optional
`.groove-studio.json` metadata. It records the model, coordinate choice
where available and compatibility profile using project-relative paths.
Only files inside the project can be saved this way. The format version
is 1. An existing settings file is backed up. You can still open an
individual input directly. No metadata is required for CLI users.

Keep the source input separate from a checked edit and from the numbered
snapshots under a batch output folder. For portability copy the project
as a unit, including run records, templates, checkpoints and segments.
The [results guide](studio-results.md) explains which outputs remain
useful independently.
