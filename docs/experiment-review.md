# Review several counts from one completed experiment

**Question.** A parameter study tracked the free c sites. Did the same saved
replicas show free q sites and c–q bonds at the second sample? This walkthrough
uses one completed study, three columns and five samples. Reviewing or exporting
counts starts **zero simulations**. The original design, seeds and task records
stay in place.

[Studio](#open-the-study-in-studio) · [Terminal](#read-the-same-data-at-a-terminal) ·
[Worked comparison](#check-the-second-sample) · [Python and Notebook](#read-a-copy-elsewhere) ·
[Recovery](#recover-a-review)

## Choose the right folder

Use GROOVE 1.2.0 to open a study made by 1.1.0 or 1.2.0. Start in the
**parent** of `study/`. Keep the installation and export outside the study.
If you have no study, [make the tutorial study](experiments-tutorial.md)
once. That separate tutorial starts nine simulations. Return here after all
nine tasks finish. Skip its run and replay steps if you already have the data.

| What you have | What you can do |
|---|---|
| `study/` with `experiment.id`, `plan.json` and the original task tree | Verify the saved counts, choose columns or times, inspect task logs and export another selection. Keep this directory to resume a checkpoint. |
| A frozen `plan.json` by itself | Inspect design headings and the planned column. There are no measurements in a plan. |
| A 1.1-style `review/` with seven files | Read the exported primary column in Python. Open the study for other columns. |
| `review-multi/` with `index.json` | Read the exported rows and columns offline with the 1.2 wheel. Copy the entire folder. There are no raw trajectories or checkpoints inside. |

Choose **one** of the following workflows. Use a fresh export name each
time. In this example the only planned column is `A(c)`. Selecting another
column marks it `post_hoc` and leaves the original plan intact.

## Open the study in Studio

1. In [native Studio](studio-installation.md) open **Experiments** (Alt+8).
   In Design, enter the folder path with Alt+P and use **Open** (Alt+O).
   Check the task list. Use **Compare** (Alt+K). Opening the folder does
   not start or resume work.
2. Start with the planned curve. Choose **All** (Alt+A) to select all three
   headings in file order. Or tick individual headings in the order you want.
   Clear a check to remove a column. Keep at least one selected.
3. Choose **Previous** three times from the last row to reach row 2,
   `3e-07` seconds. Read the mean, n, SD, SEM and baseline difference.
   Choose the `A(q)` and then `A(c!1).A(q!1)` tabs (Alt+J cycles through
   them). The current row stays fixed as the plot and table change.

![Free c sites at the second saved time](../rust/reports/review12/screens/site.png)

4. Choose **Show** next to the source task count (Alt+I). Find `c001-r001`
   and seed 123. The current bond count is 1. Check the attempt, data path
   and original row against the [worked values](#check-the-second-sample).

![One bond for seed 123 and the other source counts](../rust/reports/review12/screens/bond-sources.png)

5. **Last** (Alt+G) moves the cursor only. Hiding a curve affects only the
   display. Choose **Only row 2** while on row 2 to share a single sample,
   or **All saved rows** for the full tutorial. Alt+W switches these settings.
   Check both the export scope and the selected column count. Enter a new
   path ending in `review-multi` (Alt+U), then **Export** (F7). Wait for
   the saved path before moving the folder.
6. **Restore primary** (Alt+P on the comparison page) returns to the
   original seven-file export. Reopening the study also starts with its
   planned column. **Cancel read** (Alt+X) discards a pending read. If loading
   fails, resolve the reported file problem and reload the saved counts.

![Full export after inspecting the final row](../rust/reports/review12/screens/all-rows.png)

## Read the same data at a terminal

Put the [serial or desktop package](getting-started.md) `bin` directory
on PATH. On Kodiak use a compute allocation for these commands.
First check which program and plan you opened. Run this block in Bash or Fish
from the parent of `study`. The three JSON files and the new directory are
outputs. Use a fresh working copy if those names already exist.

```bash
groove --version
groove experiment columns study
groove experiment compare study --column 'A(c)' --column 'A(q)' --column 'A(c!1).A(q!1)' --row 2 > row2.json
groove experiment compare study --column 'A(c)' --column 'A(q)' --column 'A(c!1).A(q!1)' --last > last.json
groove experiment export study --column 'A(c)' --column 'A(q)' --column 'A(c!1).A(q!1)' --out review-multi > review.json
```

Expect `groove 1.2.0`, primary `A(c)`, `verified_tasks` equal to 9 and
the ordered headings above. Quote names literally, including punctuation.
For another model use its own headings. Request each once. Selecting only
post hoc columns still reports the planned name. Leave out `--column` to
keep the original single-column JSON and seven-file export. Even **one**
explicit column opts into the new layout.

- Omitting the row selector includes every saved sample. Choose at most one of
  `--row 2` (data rows start at 1), `--time 3e-07` (exact printed seconds)
  or `--last`. Use a row number for repeated labels. GROOVE checks the
  entire sampling grid even when you ask for one row.
- `compare --partial` is a descriptive view of available completed tasks.
  Inspect exclusions and n. Incomplete sets have no contrasts or slopes.
  Empty groups have no estimates. One observation has a mean only.
  An export needs a complete study.
- Use [the Bash script](examples/review.sh) or [the Fish script](examples/review.fish)
  as a shortcut. Set `GUIDES` to the absolute folder containing this guide.
  For a serial archive this is `src/docs` inside the installation. For a
  desktop archive it is `docs`. The scripts take a study and a new output path.

```bash
bash "$GUIDES/examples/review.sh" study bash-review
```

```fish
fish --no-config "$GUIDES/examples/review.fish" study fish-review
```

**PBS.** Use [review.pbs](examples/review.pbs) for saved results. From a
writable parent, create `target/pbs-logs` and submit the template with
absolute `GROOVE_PREFIX` and `STUDY` variables. On [Kodiak](kodiak.md)
select a currently available queue. The template needs one core and creates
`target/pbs/<job-id>/review-multi` plus logs and JSON. The separate
`experiment.pbs` template manages simulation tasks.

## Check the second sample

Each condition has three independent streams. The low, baseline and high
`offRatekb` values are 5 × 10⁸, 10⁹ and 1.5 × 10⁹ s⁻¹, with seeds
123–125, 126–128 and 129–131 respectively. Rows 2 and 4 have the same
pattern in this Linux example. Δ is the group mean minus the baseline
mean. The two site columns have identical numbers here.

| Column | Group | Counts in replica order | Mean | Sample SD | SEM | Δ | Δ % |
|---|---|---|---:|---:|---:|---:|---:|
| `A(c)` or `A(q)` | low | 2, 3, 3 | 8/3 | 1/√3 | 1/3 | −1/3 | −100/9 |
| Each site column | baseline or high | 3, 3, 3 | 3 | 0 | 0 | 0 | 0 |
| `A(c!1).A(q!1)` | low | 1, 0, 0 | 1/3 | 1/√3 | 1/3 | +1/3 | undefined |
| Bond column | baseline or high | 0, 0, 0 | 0 | 0 | 0 | 0 | undefined |

The bond baseline is zero. Percent change is undefined even for 0 against
0. It appears as `null` in JSON, an empty CSV field and `None` in Python.
The local slope (high mean − low mean) / (2h), with h = 5 × 10⁸ s⁻¹,
is +1/(3 × 10⁹) for each site and −1/(3 × 10⁹) for bonds in
`copies / (s^-1)`. See the [statistical contract](experiments.md#statistical-contract)
for eligibility and unavailable values. The plotted error bars show ±1 SEM.

At rows 1, 3 and 5 every replica has 3 free sites of each type and 0 bonds.
All slopes are zero there. The final sample alone would miss both changes.
For task `c001-r001`, inspect
`study/tasks/c001-r001/attempt-1/1/DATA/copy_numbers_time.dat`.
The second data row gives two free c sites, two free q sites and one bond.
Only **one** molecule is an isolated monomer. The independent
[histogram check](analysis.md#check-one-result-first) explains why.
A cumulative count of two associations at the end can coexist with zero
current dimers.

These nine trajectories yield 135 saved integers, 45 group estimates and
15 local slopes. Neither extra columns nor additional rows increase the
number of independent replicas. Three replicas per condition illustrate
software behavior. They cannot establish a parameter effect or causation.

## Read a copy elsewhere

Look in `index.json` for the ordered map of headings to numbered folders.
This selection puts the bond in `columns/0003/`. Open its `comparison.svg`
and check the corresponding `observations.csv`, `summary.csv`,
`sensitivity.csv` and `comparison.json`. In `sources.csv` match task,
selected attempt and row. The `retained` flag identifies the contributing
source when a restart has a shared boundary. Keep both records in the
archive. The shared `plan.json` and `status.json` identify the original
tasks. Recorded host paths may be private. Check them before sharing.

The base [Python wheel](python-installation.md) can compare a live study
with a saved review. Start in the directory containing both.

```python
import groove

names = ["A(c)", "A(q)", "A(c!1).A(q!1)"]
live = groove.Experiment("study")
saved = groove.Experiment("review-multi")
assert live.columns()["verified_tasks"] == 9
assert live.review(names)["columns"] == saved.review(names)["columns"]
```

Copy `review-multi/` and the [multi-column Notebook](examples/experiment-review.ipynb)
together to a new directory **without** `study/`. Use a kernel from the
notebook profile for the table and vector plot. To inspect the same values
in the base interpreter, run this block from the new directory.

```python
import groove

saved = groove.Experiment("review-multi")
view = saved.review(row=2)
assert view["times_s"] == ["3e-07"]
bond = view["columns"][2]
print(bond["role"], bond["groups"][0]["observations"][0])
assert bond["groups"][0]["observations"][0]["counts"] == [1]
assert len(saved.review_summary(saved.review())) == 45
```

## Recover a review

| Symptom | Action |
|---|---|
| Unknown heading, ambiguous name or wrong time | Read the exact headings from the study. Remove duplicates and use the original row number. |
| Unfinished task, active writer or conflicting histories | Inspect [status and parent attempts](experiments.md#execution-and-recovery). Wait for the writer or restore a consistent study copy. A replay cannot replace an independent replica. |
| Missing index, changed file or unknown format | Recopy the complete export. The index is written last. Keep interrupted output for diagnosis and export to a new directory. |
| Column or row absent from an export | Return to the full study. An offline report cannot reconstruct omitted measurements. |
| Directory already exists | Supply a new sibling outside the study. Keep earlier reports intact. |

`run`, `resume`, `retry`, `continue` and `replay` can launch simulations.
None is needed for this review.
