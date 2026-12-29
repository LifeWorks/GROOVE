# Choosing and transitioning desktop interfaces

[Current decision](GUI_DEFAULT_DECISION.md) · [User guide](../docs/studio.md) · [Worked example](../docs/studio-tutorial.md) · [Python API](../docs/python-api.md)

## What to use now

| Existing need | Route in 0.7.0 | Files to keep |
|---|---|---|
| Local study with an existing input | Extract the native Linux archive and open `bin/groove-studio` | Input, all referenced templates and coordinates |
| Compare old results or produce a figure | Open a run folder in **Results** and export to a new directory | Raw tables and their provenance, full exported observations and figure settings |
| Reproduce or extend work | Use **Replay** for a fresh run and **Continue** for a saved native state | All numbered run folders, staged inputs, records, checkpoints and logs |
| Existing graphical workflow or 3D playback | Keep the optional Qt installation, current launcher and provider profile as needed | Existing projects, trajectories and their timing information |
| Guided creation of a new input | Keep the Tk generator with its current output option | Generated text files and templates. The native editor can open them. |
| Scripting, notebooks or specialist objects | Keep `import groove` and the relevant extras | Environment versions, original notebook, scripts and provider constraints |
| Historical restarts, MPI or scheduled jobs | Keep the current CLI or study driver | Original launch options, rank layouts and job receipts |

Work directly on compatible files. Prefer separate copies of inputs
and new output folders. An optional project settings file does not
replace the run records. Neither the command-line solver nor Python
needs the desktop crate.

## Conditions for a future default change

1. Confirm the intended audience and supported distributions. Check an
   upgraded launcher, users who only installed the Python profile,
   a missing native binary and systems with no display. Keep explicit
   selectors and explain where the requested action is available.
2. Exercise the installation and control paths on each desktop actually
   offered, including keyboard navigation, scaling, display drivers
   and the specialist Qt fallback. Use the existing
   [acceptance cases](NATIVE_STUDIO_DEFINITION_OF_DONE.md).
3. Preserve the recorded numerical, restart and export checks.
   A change in surface controls must not change any scientific default.
4. Obtain approval before changing dispatch. Keep the previous
   selection available for a rollback without converting any files.
   Reconsider removal only if the remaining workflows have accessible
   replacements, evidence and separate approval.

Native 3D or advanced modeling would require independent decisions
based on actual demand. Current Python objects are still valuable in
notebooks and specialized tools. Migrating any one of them should
resolve a demonstrated workflow obstacle. No such future work is
scheduled by this document.
