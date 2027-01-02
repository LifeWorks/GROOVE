# Compare three conditions from one model

**Already have `study/`?** [Open it in 1.2 and compare three columns](experiment-review.md). Skip the run and replay commands on this page if you only need to inspect saved results.

**Question.** How does the saved count of `A(c)` vary across three values of `offRatekb` in the bundled example? You will inspect nine tasks before running them and send a colleague the table, figure and inputs needed to check the result.

[Experiment reference](experiments.md) · [Bash](examples/experiment.sh) · [Fish](examples/experiment.fish) · [PBS](examples/experiment.pbs) · [Notebook](examples/experiments.ipynb)

Use GROOVE 1.1.0 or the 1.2.0 candidate. Choose the [Linux desktop](studio-installation.md) or the [serial archive](getting-started.md). Both include the serial executable and example. The desktop has a `docs` folder. The serial archive keeps the same guides under `src/docs`. Use a new writable location outside the installation. On Kodiak submit computations through PBS.

## 1. Prepare the example

**Desktop.** Open `bin/groove-studio`. Choose **Create example copy…** and a new `example` folder, or open `example/model.inp` from the command-line preparation below. Keep `A.mol` and `coords.txt` beside it. Read the off-rate in the reactions section. The input has five iterations, numbered 0 through 4.

![Opening the saved input in Studio](../rust/reports/experiments11/screens/model.png)

**Terminal.** With `groove` on PATH, set `GUIDES` to the absolute directory containing this page. For example, in Bash from the extracted desktop root, run the following. In a serial installation replace `$PWD/docs` with `$PWD/src/docs`.

```bash
export PATH="$PWD/bin:$PATH"
export GUIDES="$PWD/docs"
mkdir -p "$HOME/groove-work"
cd "$HOME/groove-work"
bash "$GUIDES/examples/experiment.sh" prepare trial
```

The last command creates `trial/example` using `groove model example`, checks the input, copies [the design](examples/experiment.json) and writes `trial/plan.json` and `trial/preview.json`. It leaves `trial/study` absent. Inspect the mapping before running. The existing parser may print a warning about the example's experimental assembly behavior. This tutorial compares GROOVE with itself.

## 2. Review the design and freeze the streams

The reaction is `A(c) + A(q) <-> A(c!1).A(q!1)`. The original off-rate is `1000000000.0` s⁻¹. The low and high decks differ from the original only at that value. The coordinates, template, profile, time step of 0.3 µs and output settings remain fixed.

| Condition | offRatekb (s⁻¹) | Task IDs | Seeds |
|---|---:|---|---|
| low | 500000000 | c001-r001 through c001-r003 | 123, 124, 125 |
| baseline | 1000000000 | c002-r001 through c002-r003 | 126, 127, 128 |
| high | 1500000000 | c003-r001 through c003-r003 | 129, 130, 131 |

Open **Experiments** with **Alt+8**. There are two ways to proceed.

- To reuse the terminal plan, select `trial/plan.json` under **Plan or folder** and click **Open**. This retains its ID and seeds.
- To build a scan in Studio, choose the saved input and `coords.txt` in **Design**, leave **Optimized profile** off and click **Read model**. Choose `offRatekb` for the indicated equation. Enter `500000000,1000000000,1500000000` in **Values** and `low,baseline,high` in **Names**. Select `A(c)`, final step `4`, three replicas per condition, two jobs and **First seed** `123`. Click **Preview** (F8).

![Entering the three values and choosing the first seed](../rust/reports/experiments11/screens/design.png)

Check the preview against the table. Use **Save plan** (Ctrl+S) with a fresh file to retain the mapping. An independently entered design can have different explicit defaults and a different ID. Always exchange the same frozen file when comparing runs. The bundled CLI example has ID `4143365cf4542701`.

![Preview of all nine task and seed pairs](../rust/reports/experiments11/screens/preview.png)

## 3. Execute once

Choose one route for the same experiment.

**Studio.** Set **New folder** to a new `study` directory beside the reviewed plan. Choose the matching `bin/groove` under **Serial program**. Leave the optional first stop blank. Click **Run** (F9). Review each task and its seed on **Tasks**. **Attempt info** shows the receipt. **Read log** opens the solver log when present. Reopen the study folder at any time to refresh the history.

![Tasks after reloading the study](../rust/reports/experiments11/screens/reopen.png)

**Bash.** From the directory containing `trial`, run the prepared example.

```bash
bash "$GUIDES/examples/experiment.sh" run trial
```

**Fish.** From Fish with the same PATH, GUIDES and working directory, use the first command instead of the Bash run step. Use only the second command to inspect an existing study.

```fish
fish --no-config "$GUIDES/examples/experiment.fish" run trial
fish --no-config "$GUIDES/examples/experiment.fish" report trial/study
```

**PBS.** The [job template](examples/experiment.pbs) runs the reviewed file in one allocation on one node with two serial workers. Set `GROOVE_PREFIX` to the absolute installation root and `QUEUE` to a queue selected from current availability. Run this submission from the directory containing `trial`. Use `JOBS=1` and include `JOBS` in `-v` for a one-worker plan.

```bash
mkdir -p target/pbs-logs
export PLAN="$PWD/trial/plan.json"
qsub -q "$QUEUE" -v GROOVE_PREFIX,PLAN "$GUIDES/examples/experiment.pbs"
```

Find `job.log`, `environment.json`, `preview.json`, `study` and `review` below `target/pbs/<job-id>/`. Do not submit another fresh run to resume work. In a new allocation, open the original study and use the [recovery commands](experiments.md#execution-and-recovery).

### What if the job stops?

Stop with **F10** or issue `groove experiment stop study` while the manager is active. The tiny real example may finish first. This capture used a waiting process to exercise Stop without changing the model. Two cancelled records are distinct from the seven tasks still pending.

![Controlled cancellation in Studio](../rust/reports/experiments11/screens/cancelled.png)

Reopen the directory. **Resume pending** (Alt+R) starts the seven unclaimed tasks only. Select each cancelled task, inspect its receipt and use **Retry selected** with the correct serial program. For interrupted attempts, first verify the recorded job and solver have stopped. For a partial run, use **Continue checkpoint** and specify the new absolute step.

For a separate checkpoint exercise, start from the directory containing `plan.json`. This deliberately stops only the first task at step 2 and continues it to step 4. The final replay adds history, leaving one independent trajectory for this task.

```bash
groove experiment run plan.json --out segmented --task c001-r001 --until 2
groove experiment continue segmented --task c001-r001 --until 4
groove experiment resume segmented
groove experiment status segmented
groove experiment replay segmented --task c001-r001
```

## 4. Interpret the comparison

In Studio choose **Compare** (Alt+K), then select row 2 or 4. Use the group checkboxes to hide a curve. The table and export still include every group. A long series may be thinned for display. The exported data use the full chosen rows. The plot for this short series is in microseconds. The CSV and exported SVG use seconds.

![Group means, sample sizes and local difference in Studio](../rust/reports/experiments11/screens/comparison.png)

From inside `trial` or the PBS job directory, inspect a single row or rebuild the full report from the existing study.

```bash
groove experiment compare study --row 2
groove experiment compare study --last
groove experiment compare study --time 3e-07
```

The [observations](../rust/reports/experiments11/controls/observations.csv) at 0.3 µs and 0.9 µs give the same result.

| Group | Counts by replica | Mean | Sample SD | SEM | Mean − baseline | Change |
|---|---|---:|---:|---:|---:|---:|
| low | 2, 3, 3 | 2.666667 | 0.577350 | 0.333333 | −0.333333 | −11.1111% |
| baseline | 3, 3, 3 | 3 | 0 | 0 | 0 | 0% |
| high | 3, 3, 3 | 3 | 0 | 0 | 0 | 0% |

At 0, 0.6 and 1.2 µs all counts are 3. Checking only the last sample would miss the earlier differences. At row 2 the local slope is (3 − 8/3) / 1000000000, about **3.33333 × 10⁻¹⁰ copies per s⁻¹**. It is zero at the final sample. A single trajectory explains the difference in the low group. This small example tests software behavior. It cannot establish a biological effect or statistical significance.

## 5. Export and reproduce

Choose a fresh folder under **Comparison** and click **Export** (F7). The scripts have already written `review`. To build a second export without starting any solver, use the first command below. The second command intentionally starts one new trajectory from the saved materials. Keep that copy separate from the sample.

```bash
groove experiment export study --out review-again
groove experiment run review/plan.json --out reproduced --task c001-r001
```

![Successful export to a fresh folder](../rust/reports/experiments11/screens/export.png)

Review the [reference summary](../rust/reports/experiments11/controls/summary.csv), [local slopes](../rust/reports/experiments11/controls/sensitivity.csv) and [full vector chart](../rust/reports/experiments11/controls/comparison.svg). Transfer the entire `review` folder to a colleague. To change time selections or continue a checkpoint, keep the full `study` as well.

With the [Python wheel](python-installation.md), open the exported data from their parent directory.

```python
import groove
study = groove.Experiment("review")
print(study.plan["seeds"])
print([r for r in study.summary() if r["row"] == 2])
print(study.compare()["local_slope"])
```

For an interactive table and an inline vector figure, copy [experiments.ipynb](examples/experiments.ipynb) beside `review` and run it with the notebook profile. Its four code cells only read saved records. No simulator or scheduler is required for this step.
