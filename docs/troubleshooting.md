# Diagnose a GROOVE installation

[Quick start](getting-started.md) · [Platform choices](platform-support.md) · [Studio](studio.md) · [Restart](reproducibility.md)

Start with `groove --version` and `groove doctor` where the program
will actually run. Use `groove doctor --json` for a machine-readable
inventory. It reads executable paths, versions and package metadata.
It leaves the environment alone. A missing optional viewer or MPI
launcher does not prevent a serial simulation.

| Symptom | First action |
|---|---|
| Wrong GROOVE version | Use the absolute executable path under the chosen installation. Match the archive and its manifest. |
| Wheel rejected by pip | Match OS, CPU, Python ABI and glibc floor. Keep the original wheel filename and read [the tested combinations](platform-support.md). |
| Prefix already exists | Keep `install.log` and `installed.txt` if present. Select a new directory for a clean retry. |
| Missing Python distribution | Use a local wheelhouse resolved for that Python build. Select a [profile](python-installation.md#choose-a-profile) with the required libraries. |
| CLI and notebook disagree | Compare the selected kernel with `GROOVE_PYTHON` and the doctor's interpreter. Restart the kernel after changing environments. |
| The old GUI appears | The full profile includes the upstream layout. Use the independent desktop profile in a separate environment for the GROOVE controls. |
| No display or GLX | Use [SVG export](visualization.md#a-chart-with-only-the-serial-executable) in the job. Open the data on a graphical workstation later. |
| Native viewer missing | Install the optional viewer separately and put its directory on the current PATH. The base wheel has no viewer executable. |
| No results discovered | Check the selected project depth and the `DATA` directory under each run. Choose the actual run for a single series. |
| Old import remains | Read the [migration report](migration-tool.md). Handle dynamic code, aliases in unsupported imports and old deep modules manually. |
| PBS wrapper found but MPI version unknown | Load the matching MPI module and use the package launch check inside the allocation. See [Kodiak](kodiak.md). |
| Continuation fails | Keep original inputs, solver mode and checkpoint together. Use the native state or the documented historical import route. Preserve rank shards for distributed jobs. |

When reporting a problem include the version, OS, command, selected
profile and shortest reproducible example. Keep private paths and
unpublished results out of public reports.
