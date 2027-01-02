# Plan and compare a parameter study

[Run the nine-task tutorial](experiments-tutorial.md) · [Design file](examples/experiment.json) · [Notebook](examples/experiments.ipynb) · [Reproduction](reproducibility.md)

Use `groove experiment` to hold the input, coordinates and output schedule fixed while varying selected model fields. Each condition has its own independent replicas. A task is one condition and one replica. It retains its seed through retries and has one place in the analysis, regardless of the number of attempts.

Use [batch](reproducibility.md) for replicas of a single model. Use [study](studies.md) for a recorded single trajectory with the existing parallel programs. Experiments launch local **serial** processes. The CLI, native Studio and the Python reader use the same Rust plan and estimators.

## Design and plan

Write UTF-8 JSON. A design describes what to capture. A frozen plan embeds the inputs. Start from [experiment.json](examples/experiment.json), or use **Experiments → Design** in [Studio](studio.md). Save the input before reading it.

| Design field | Meaning |
|---|---|
| `format` | Required `groove-design/1`. Unknown formats and unknown settings fail. |
| `input` | Required path relative to the design file. Use a NERDSS input or a `groove-model/1` JSON project. Keep referenced templates with the input. |
| `coordinates`, `optimized` | Optional relative initial coordinates and Boolean profile switch. Default to model initialization and the original profile. A model JSON already specifies both, so omit both keys for that input. |
| `column` | Required unambiguous copy number heading, including its spelling and site names. One column per plan. |
| `until` | Optional absolute last step. Default to the model endpoint. Cannot exceed it. The deck sets the output schedule. |
| `scan` or `conditions` | Choose one. Supply at least two distinct conditions with exactly one unmodified baseline. |
| `baseline` | Optional exact name of the unmodified condition. If omitted, GROOVE finds the unmodified condition. |
| `replicas` | Required positive integer per condition. Task order follows the design, then replica number starting at one. |
| `seed` or `seeds` | First seed for consecutive assignment or an explicit integer list, one per task. Omit both for automatic assignment. |
| `jobs` | Maximum simultaneous serial children. Default 1. Must be positive and no larger than the task count. |

### Supported parameters

An edit uses `field` and a finite JSON number called `value`. Supply `file` for a template, using its name in the model snapshot. By default the input deck is searched. Narrow the search with `section` or the full `reaction` equation. A unique match is mandatory. A scan uses the same locator with `values` in place of `value`. Include the original numeric value exactly once. Optional `names` must correspond one for one to the values. Without them the original is called `baseline` and other names include the field and value.

| Scope | Existing scalar | Unit used in sensitivity |
|---|---|---|
| `reactions` | `offRatekb`, `offRateMacro` | s⁻¹ |
| `reactions` | `sigma` | nm, strictly positive |
| `reactions` | `loopCoopFactor` | dimensionless |
| `reactions` | `onRate3Dka`, `onRate3DMacro` | Left unspecified. Check the reaction convention before interpreting. |
| `template` | `mass` | Left unspecified. |

Use the existing field's units. All inputs must be nonnegative and pass the model editor and parser. Model validation cannot establish scientific suitability. A recognized field must be effective for the selected reaction and profile to have scientific meaning. For instance, check the model's rate convention before drawing conclusions.

For named multi-edit conditions, remove `scan` and set `conditions` to an array like this one. If the design names a baseline, use `baseline` here. This is the syntax of a design fragment, without new experimental data.

```json
[
  {"name": "baseline", "edits": []},
  {"name": "variant", "edits": [
    {"section": "reactions", "field": "offRatekb", "value": 500000000},
    {"reaction": "A(c) + A(q) <-> A(c!1).A(q!1)", "field": "onRate3Dka", "value": 20000000}
  ]}
]
```

Every variant starts from the same source snapshot. An empty edit list designates the baseline. Repeated fields within a condition, unchanged explicit edits, ambiguous matches, duplicate labels or equivalent sets of changes, negative rates and expression strings fail. GROOVE preserves the other lines and comments. Structured experiments cannot change counts, reaction topology, sampling, time step or initial coordinates between groups.

### Freeze before running

```bash
groove experiment create experiment.json --out plan.json
groove experiment inspect plan.json --check-source experiment.json
groove experiment preview plan.json --out study
```

`create` writes a new `groove-experiment/1` file. It records the design, embedded model and template text, optional coordinates, profile, step limit, task count, original and changed scalar values, model identifiers and final seeds. Each task has an ID such as `c001-r001` and a relative initial directory. Inspect returns the validated plan. Preview omits the model text, shows changes, all tasks, destinations and required cores, and checks an optional new destination. Neither query creates a run or starts a solver.

Seeds are integers from 0 through 4294967295. GROOVE rejects overflow and repeated effective streams across the plan, including simultaneous 0 and 4357. Automatic seeds are fixed by creation or Studio preview. Keep that exact plan. Creating another plan can generate another mapping. Concurrency and launch order cannot change it. Reopening the plan reconstructs each condition and checks the saved mapping. Preserve the plan intact. Use a new filename to freeze deliberate changes.

`--check-source` rebuilds the design with the saved streams and refuses drift. Without it, GROOVE uses the frozen inputs even if the live directory has moved. The plan ID identifies equivalent frozen content. Historical host paths in command receipts describe the original execution. GROOVE resolves the task tree relative to the experiment, so it can be copied with its contents when idle.

## Execution and recovery

Run `groove experiment --help` for the full syntax. Below, `PLAN` denotes a frozen file, `DIR` an experiment directory, and `ID` a task from status. Each successful action writes JSON to standard output and returns 0. An error, failed execution or user stop returns a nonzero code on the executing command with a diagnostic on standard error. The `stop` request itself can succeed before shutdown finishes. Read status after the writer exits. Do not interpret a successful query as a successful simulation.

| Action after `groove experiment` | Effect |
|---|---|
| `run PLAN --out NEW_DIR` | Start in a fresh directory. Use `--task ID` for just one replica. An optional `--until STEP` below the frozen endpoint leaves a partial trajectory. |
| `status DIR` | Return `groove-status/1` with the active flag, identities, states, request history, program, host, process and available PBS and exit records. |
| `stop DIR` | Ask the active supervisor to stop launching and join its children. Retain logs and results. |
| `resume DIR` | Start pending tasks only, optionally with `--task ID`. Repeating this when none remain launches nothing. |
| `retry DIR --task ID` | Create a new attempt for a failed or cancelled task, retaining the original seed and target. A failed continuation uses its original parent checkpoint. |
| `continue DIR --task ID --until STEP` | Advance a successful partial attempt to a later absolute step within the plan. Validate the source checkpoint and inherit its saved stream. |
| `replay DIR --task ID` | Start a completed replica again from the snapshot. Record its output separately. It never replaces the independent observation. |
| `columns PLAN_OR_DIR` | List exact model headings in file order, the primary column and how many completed task tables were verified. |
| `compare DIR` | Rebuild the grouped analysis from saved files. `--partial` explicitly requests descriptive results for completed tasks when others are missing. |
| `export DIR --out NEW_DIR` | Save a complete review bundle. Use a new folder outside the study, including for a primary-only export. |

Use `--jobs N` to reduce the frozen concurrency. A single manager holds the writer lock. Use a filesystem supporting file locks. The CLI normally uses its own serial executable. `--executable PATH` selects a matching serial program. Use one allocation, one manager and one CPU per child. On [Kodiak](kodiak.md), run computations through PBS.

Each task keeps numbered `attempt-N` journals. Look in `request.json` and `result.json` and follow `directory` from status to the staged `run.json` and `output.log`. Early launch failures may only have the journal. A continuation has its own attempt and a `segment-N` below the original replica. A replay has its own history. The selected trajectory follows the last non-replay attempt and its parents. A task can remain completed during a replay. Inspect the active flag and the last attempt to monitor it.

| State | Next step |
|---|---|
| pending | Resume the experiment. |
| running | Check status or stop the active manager. |
| partial | Continue from the recorded checkpoint. A changed or absent checkpoint blocks continuation. |
| completed | Compare or request a separate replay. |
| failed or cancelled | Read the receipt. Correct the environment and retry the selected task. |
| interrupted | Inspect the host, PID, PBS job, last request and child receipt. Verify that no manager or solver is still working. Only then use `retry DIR --task ID --confirm-stopped`. |

A local live child or a known unfinished PBS job can block recovery. The manager cannot establish the state of every remote host or expired scheduler record. The explicit confirmation is your decision. Preserve disputed files separately and restore a consistent copy if a journal is damaged or an unassigned directory appears under `tasks/`. A restart requires a valid completed segment. A retry of an interrupted first segment starts from the original input.

## Statistical contract

Use all saved rows by default. Choose one of `--last`, `--row N` (one-based) or `--time SECONDS` on compare or export. Time is the exact printed field in seconds. Repeated labels retain their row numbers. Choose `--row` to disambiguate. The complete original grids, header, units and row order must agree even if you select just one row.

GROOVE verifies source files and receipts, joins consecutive segments within a replica, then groups independent trajectories by condition. One trajectory supplies one integer count per row. Shared segment endpoints follow the existing join rules. There is no interpolation, missing-value substitution or pooling across conditions. Complete results require every planned observation. The descriptive view lists exclusions by task. It withholds contrasts and slopes for incomplete sets. Conflicting ownership, changed data or incompatible grids require investigation even in this view.

- `planned`, `completed` and `n` report intended replicas, successful trajectories and effective independent observations. A group with no valid observations has no estimates. For one observation only the mean is available.
- For n ≥ 2 GROOVE uses the existing ensemble estimator. Sample SD uses denominator n − 1. SEM = SD / √n measures the standard error of the mean. It is not a confidence interval.
- The signed difference is the condition mean minus the baseline mean. Percent change is 100 times that difference divided by the baseline mean. A zero baseline leaves percent undefined. Undefined numbers are null in JSON and blank in CSV.
- A local slope requires exactly three groups, the same single scalar with a known unit, low and high on either side of the original value at equal spacing h, and at least two independent trajectories per group. The slope is (high mean − low mean) / (2h) in copies per parameter unit. The spacing test accounts for floating-point representation using four machine epsilons times the largest absolute parameter. Unresolved steps are rejected. Ineligible comparisons give a reason. Replicate noise and finite spacing limit interpretation. A slope establishes neither causation nor significance.

## Review several columns

Repeat `--column NAME` on `compare` or `export` in the desired order.
The plan retains its original `column`. All other names are `post_hoc`.
The reader validates the same trajectories, segment boundaries and original
grid once for the selection, then applies the above estimator to each column.
A single explicit name also uses the new layout. See the
[worked review](experiment-review.md) and [offline example](examples/experiment-review.ipynb).

The new `groove-experiment-review/1` index maps the exact name and role to
a numbered folder per column. Each contains the three CSV tables and SVG
described below and a `groove-experiment-column/1` JSON document.
The root holds one plan, status and `sources.csv` for the shared parent
chains. `index.json` is written last. Its analysis fields identify the
reader separately from the original solver recorded in `sources.csv`.
A locally compiled reader may lack a build revision. The membership
checks detect accidental changes. Copy all files without editing them.

## Review bundle

Without an explicit column request, the following seven files retain the 1.1 format.

| File | How to use it |
|---|---|
| `plan.json` | Validate the exact model and seeds. Re-run a selected identity in a new location. |
| `status.json` | Review attempts, commands, exit states, parent indices, profiles, package revisions and job IDs. Unavailable metadata may be null. |
| `observations.csv` | One row per condition, replica and retained sample. Includes task, seed, one-based row, printed time, column and integer count. |
| `summary.csv` | Group statistics, planned and completed counts, n, signed differences and percentages. |
| `sensitivity.csv` | Local slope and unit, or a reason for withholding it. |
| `comparison.json` | `groove-comparison/1` with observations, relative source paths, selection, methods and estimates. Written last. |
| `comparison.svg` | One panel per condition with common time and count scales, n, parameter values, means and ±1 SEM when available. |

Keep the **full experiment directory** for checkpoint continuation, auditing raw logs and recomputing another selection. The export is a portable review bundle. The Python reader can also inspect it offline. To share results, consider that absolute command paths and recorded host names may identify the original environment.
