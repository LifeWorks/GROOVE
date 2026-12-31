# Installed GROOVE 1.0.0 · a first experiment and an upgrade

[New user guide](../../../../docs/first-project.md) · [Build 1820bcf9](https://github.com/LifeWorks/GROOVE/commit/1820bcf9a368aedaa2b65562fa4afd32ddc14c53) · [Installed checks](../jobs/381764.log.txt) · [33 original captures](captures.tsv) · [Independent readback](../jobs/381950.log.txt)

These images came from the extracted Linux x86-64 desktop on a job-local X11 display. The recordings show three distinct experiments. Each used the installed programs and new writable directories. The job directories in the JSON files identify the original test workspace.

## Create, check and export a project

1. From [Welcome](screens/first/welcome.png), select [Create example copy…](screens/first/new-project.png). The [existing target](screens/first/existing.png) kept its original file. Choose the unused name `workspace`.
2. Press **F4**. The [check](screens/first/checked.png) reads a single molecule template, three copies and a reversible reaction. The [summary](first/summary.json) reports a last iteration of 4 and a step of 0.3 µs. The index starts at zero.
3. Use **Alt+3** for Simulation, **Alt+S** to select the seed, **Ctrl+A** to replace the current value, then enter `123`. Inspect the [F8 preview](screens/first/preview.png) before starting with **F9**. The [run record](first/run.json) contains the actual seed and command.
4. Open Analysis with **Alt+5**. Press **F7** to [export](screens/first/export.png) the selected series. The [keyboard log](first/actions.log.txt) records each state transition.

![GROOVE Studio analysis with the five recorded points](screens/first/analysis.png)

| Time in µs | A(c) | A(q) | Bound pairs |
|---:|---:|---:|---:|
| 0.0 | 3 | 3 | 0 |
| 0.3 | 2 | 2 | 1 |
| 0.6 | 3 | 3 | 0 |
| 0.9 | 2 | 2 | 1 |
| 1.2 | 3 | 3 | 0 |

The [raw table](first/copy_numbers_time.csv) and [CSV](first/counts.csv) store seconds. [SVG](first/counts.svg) and [PNG](first/counts.png) show microseconds. The [export record](first/provenance.json) specifies the factor of 1,000,000, selected column, data source and absence of interpolation. Each site count plus its bound pair count equals three. [All 20 files](first.tsv) matched a direct run. [PBS 381864](../jobs/381864.log.txt) matched the values in the Bash and Fish instructions.

## Edit and move a model

The [installed CLI](cli.json) and [Python](python.json) produced identical portable records. In a separate [editor session](prepare.log.txt) change `nItr` from 5 to 7, [check the draft](screens/launch/checked-draft.png) and [save](screens/launch/save-snapshot.png) a [portable snapshot](model.groove.json). The source files stay unchanged. [Restore](screens/launch/restore-snapshot.png) in a path with spaces and a Greek letter, then inspect [site geometry](screens/launch/restored-geometry.png), [preview](screens/launch/snapshot-run.png) and [run](run.json). The [restore log](restore.log.txt) includes the [results](screens/launch/snapshot-result.png) and [3D view](screens/launch/snapshot-frame.png).

[All 23 files](snapshot.sha256) matched a direct reference on the edited model. The [seven observations](copy_numbers_time.csv) cover 0 to 1.8 µs. The independent reader checked both sites and conservation at every step.

## Continue older data

The [0.9.0 upgrade](upgrade.log.txt) used the [stored checkpoint](screens/upgrade/previous-restart.png), absolute stop 4 and [joined results](screens/upgrade/previous-joined.png). The [resumed state and both continuous controls](restart.sha256) agreed byte for byte. The separate [replica log](interaction.log.txt) includes user cancellation, failure retention, new seeds, replay, ensemble statistics and concatenation.

For the longer control, [381606](../jobs/381606.log.txt) ran the original 0.9.0 installation and saved the state at iteration 10,000,000. [381813](../jobs/381813.log.txt) ran the candidate both from scratch and from that older state. The [three checkpoints and three time series](continuity.tsv) match within their respective groups. The [complete count series](long-counts.csv.gz) has 40,001 rows covering 0 to 2 seconds, always totaling 108. The input checkpoint retained its digest.

## What the totals include

[381942](../jobs/381942.log.txt) stopped when the first inventory script looked for the additional example in the wrong test file. [#732](https://github.com/LifeWorks/GROOVE/issues/732) binds that case to `tests/workflow.rs` in the frozen source. [381950](../jobs/381950.log.txt) read the stored transcripts and installed results without rerunning the simulations.

- [Test identity ledger](serial-checks.tsv) and [interrupted regression](../regression/) account for 1,130 passes and 63 retained ignores across the 32 targets.
- [44 workflow records](contracts.tsv) preserve the 173 historical points. [Installed cases](cases.tsv) include the optional Python, Qt, Tk and specialist integrations. X07, P06 and P07 retain earlier scheduling, timing and upstream evidence.
- [Linux input inventory](linux-artifacts.tsv) and [input digests](linux-SHA256SUMS) identify the eight files before the hosted wheels were added. [Runtime libraries](graphics.txt), [display](display.txt) and [no-display behavior](no-display.txt) describe the tested Linux installation.
