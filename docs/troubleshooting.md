# Diagnose a GROOVE installation

[Quick start](getting-started.md) · [Platform choices](platform-support.md) · [Studio](studio.md) · [Restart](reproducibility.md)

**First project already exists.** Choose a different, unused folder.
Keep the original folder if you need its experiment records.
See [the example and expected counts](first-project.md).

Start with `groove --version` and `groove doctor` where the program
will actually run. Use `groove doctor --json` for a machine-readable
inventory. `package_revision` is the recorded source commit in a packaged
installation or `null` when no matching build record is available. It reads executable paths, versions and package metadata.
It leaves the environment alone. A missing optional viewer or MPI
launcher does not prevent a serial simulation.

| Symptom | First action |
|---|---|
| Wrong GROOVE version | Use the absolute executable path under the chosen installation. Match the archive and its manifest. |
| Wheel rejected by pip | Match OS, CPU, Python ABI and glibc floor. Keep the original wheel filename and read [the tested combinations](platform-support.md). |
| Prefix already exists | Keep `install.log` and `installed.txt` if present. Select a new directory for a clean retry. |
| Missing Python distribution | Use a local wheelhouse resolved for that Python build. Select a [profile](python-installation.md#choose-a-profile) with the required libraries. |
| CLI and notebook disagree | Compare the selected kernel with `GROOVE_PYTHON` and the doctor's interpreter. Restart the kernel after changing environments. |
| No frames for a joined table | Open a numbered run with `DATA/PDB` or `DATA/trajectory.xyz`. Select its last real continuation to [follow restarts](studio-trajectory.md). |
| Iteration only or missing XYZ layout | Choose **Model…** and supply the original input with the associated molecule files. Keep the staged inputs for every continuation. |
| Missing bonds or state labels | Check which step was recorded. Group membership alone cannot identify a site pair. See [recorded evidence](studio-trajectory.md#interpret-a-selection). |
| The wrong desktop opens | `groove studio` prefers the installed native desktop. Pass `--native` or `--qt` explicitly. The `gui` default, `--seed` and `--coordinates` select the Python desktop. Check the path with `groove doctor`. |
| Cannot open a model JSON | [Check the file type](studio-model-projects.md). Use a GROOVE snapshot to restore a project, the Python loader for System records, and Restart to continue a run. |
| A template or coordinate file is missing | Check names relative to the input and choose the coordinates explicitly. Save to a new path. |
| The old Qt layout appears | The full profile includes the upstream layout. Use the independent desktop profile in a separate environment for the GROOVE controls. |
| No display or GLX | Use [SVG export](visualization.md#a-chart-with-only-the-serial-executable) in the job. Open the data on a graphical workstation later. |
| Native desktop missing | [Extract the desktop archive](studio-installation.md). A base wheel and a lightweight serial package do not contain `groove-studio`. |
| Native display fails | Run `bin/groove-studio --check-display` in the desktop folder. Check the X11 session, XKB and OpenGL libraries, including the graphics driver. |
| Start is disabled | Save the checked input and select Preview again after changing settings. Verify the solver path and that the numbered destinations are unused. |
| Zero percent during a run | Check the selected replica, elapsed time and log. The displayed index follows saved count samples. The solver may buffer output for many steps. |
| Cannot compare runs | Check independent streams, distinct files, fields and identical printed time grids. Keep the original measurements intact. |
| Export has more rows than expected | Zoom is visual. Apply explicit bounds and choose Selected interval on the Export page. |
| No results discovered | Check the selected project depth and the `DATA` directory under each run. Choose the actual run for a single series. |
| Old import remains | Read the [migration report](migration-tool.md). Handle dynamic code, aliases in unsupported imports and old deep modules manually. |
| PBS wrapper found but MPI version unknown | Load the matching MPI module and use the package launch check inside the allocation. See [Kodiak](kodiak.md). |
| Continuation fails | Keep original inputs, solver mode and checkpoint together. Use the native state or the documented historical import route. Preserve rank shards for distributed jobs. |

When reporting a problem include the version, OS, command, selected
profile and shortest reproducible example. Keep private paths and
unpublished results out of public reports.
