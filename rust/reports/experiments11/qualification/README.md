# Installed experiment, Linux x86-64

[Build ee2ac44c](https://github.com/LifeWorks/GROOVE/commit/ee2ac44c38bd94f4c19bf83bc75a3dfd37b4ee37) · [Builder IDs and sizes](../artifacts.tsv) · [Digests](../SHA256SUMS) · [Job register](../jobs.tsv) · [Instructions](../../../../docs/experiments-tutorial.md)

## What to review

[The frozen plan](review/plan.json) includes the original input, template and coordinates. These are the actual prepared decks from the first replica under each condition in [PBS 382242](../382242.log.txt). File names are retained so each directory can be used independently.

| Condition | offRatekb (s⁻¹) | Prepared files | Seeds |
|---|---:|---|---|
| low | 500000000 | [input](inputs/low/model.inp) · [template](inputs/low/A.mol) · [coordinates](inputs/low/coords.txt) | 123–125 |
| baseline | 1000000000 | [input](inputs/baseline/model.inp) · [template](inputs/baseline/A.mol) · [coordinates](inputs/baseline/coords.txt) | 126–128 |
| high | 1500000000 | [input](inputs/high/model.inp) · [template](inputs/high/A.mol) · [coordinates](inputs/high/coords.txt) | 129–131 |

Check the [preview](pbs/preview.json) against the [actual tasks](pbs/status.json). The [review directory](review/) is an unchanged export from the PBS template. Its status contains original host and process provenance. Copy all seven files together to open it in Python. Use the [executed notebook](executed-experiments.ipynb) alongside it. The notebook ran against the corresponding Studio export. The two exports have different execution receipts and identical scientific tables.

| Installed operation | Evidence |
|---|---|
| Read the model and enter a scan | [Model](desktop/screens/model.png) · [Design](desktop/screens/design.png) · [Saved design](desktop/saved.json) |
| Open the CLI plan and run | [Preview](desktop/screens/preview.png) · [Tasks](desktop/screens/tasks.png) · [Events](desktop/interaction/launch.interaction.log.txt) |
| Exercise Stop and resume separately | [Live](desktop/screens/active.png) · [Cancelled](desktop/screens/cancelled.png) · [Reopened](desktop/screens/resumed.png) · [History](desktop/recovery.json) |
| Reopen the completed study | [Window](desktop/screens/reopen.png) · [Native status](desktop/cross-status.json) · [Relocated CLI status](desktop/cli-status.json) |
| Compare and toggle curves | [Comparison](desktop/screens/comparison.png) · [Visibility](desktop/screens/toggle.png) · [Events](desktop/interaction/reopen.interaction.log.txt) |
| Export and replay one identity | [Export](desktop/screens/export.png) · [Chart](review/comparison.svg) · [Replay request and results](replay.json) |

![Installed Studio showing the fourth saved row](desktop/screens/comparison.png)

[Studio](../382232.log.txt) ran from an external directory containing spaces and a Greek letter. Its application processes used an empty PATH, an isolated home and system X11/OpenGL. [The driver](../../../pbs/experiments_ui.sh) and independent readers had their own tools. The controlled stop used a waiting program. Recovery preserved two cancellations and launched seven previously pending tasks. The complete nine-task run used the packaged solver.

[Readback](../382253.log.txt) relocated the desktop study, regenerated the review directory, compared every file, and checked the common outputs against the PBS example. [All 19 identity checks](identities.tsv) cover nine installed desktop runs, nine installed PBS runs and one portable replay. Each has the corresponding direct solver control, with matching input, count file, final coordinates and native checkpoint. The independent sample stays at three per condition. See the [raw direct counts and recovery controls](../controls/).

## Build and installation evidence

- [Diff of the 27 reviewed source files](source-diff.txt) from v1.0.0, with old and new Git object IDs. The [two packaging changes](packaging-diff.tsv) after the single regression have no application changes.
- [Desktop build](desktop/BUILD.txt), [system graphics](desktop/graphics.txt), [headless diagnostic](desktop/no-display.txt), [actual display](desktop/display.txt), [terminal Bash](desktop/guide-bash.txt) and [Fish](desktop/guide-fish.txt). The host XKB library logged unrecognized compose entries. Loading, keyboard input and export passed under Xvfb. No host settings were changed.
- [1.0.0 → 1.1.0 desktop continuation](desktop/restart.sha256) compared the saved checkpoint with continuous runs from both versions.
- [Python installs](python/installed-interpreters.tsv) used one wheel on five versions. The [system interpreter](python/system311.log.txt) was CPython 3.11.13.
- The source archives, binary packages and wheel live in `target/pbs/382247.bcm11/packages/`. Each builder also retains its original outputs. No distribution files were published.
