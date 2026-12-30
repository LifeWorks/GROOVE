# From a model to a figure in GROOVE Studio

[Install](studio-installation.md) · [Keyboard guide](studio-keyboard-shortcuts.md)

Use this walkthrough on a Linux desktop with a display. It needs the
native desktop archive and the files shipped inside it. No scripts,
additional packages or network service are required. On Kodiak, use
a [PBS allocation](kodiak.md) for all computation.

## 1 · Make a working copy

[Extract the native desktop package](studio-installation.md). In the
file manager copy the folder `examples/replay` to a writable location,
such as `Experiment β` in Documents. Keep `model.inp`, `A.mol` and
`coords.txt` together. Open `bin/groove-studio`, choose **Browse…**
and select the copied `model.inp`. The welcome page also has an
**Open example model** button for viewing the bundled original.

![Model editor immediately after opening the input](../rust/reports/studio07/screenshots/editor.png)

## 2 · Edit one value and check the copy

In **Model → Parameters**, click the value 5 next to `nItr`. Enter
`7`, choose **Apply** and review **Changes**. Leave the timestep at
0.3 µs. Use **Check input**, then **Save copy…**. Accept
`model-edited.inp` beside the original and check the saved copy again.
The last index is 6. The parser reports the current experimental assembly
notice. This small case checks reproducibility. It is not a model
calibration.

![Checked model copy with parameters](../rust/reports/studio07/screenshots/checked-copy.png)

## 3 · Run to step 2

Choose **Configure run**. Keep the bundled solver and the checked input.
Browse to the copied `coords.txt`. Keep the new `runs-001` destination,
one replica and one concurrent job. Set **Absolute final step** to `2`,
select **First seed** and enter `123`. Leave the NERDSS 1.4 option off.
Choose **Preview**. The range should be 0 to 2. Review it and press
**Start**.

![Settings, notice and command preview](../rust/reports/studio07/screenshots/preview.png)

This example often finishes before the first progress refresh. Studio
opens the results. The first table has three samples. Choose
**Simulation** to read the status and log. For a longer job, **Stop**
requests cancellation. Let the tutorial run finish normally.

![Completed first segment with a log and seed](../rust/reports/studio07/screenshots/completed.png)

## 4 · Continue without resetting the random stream

Click **Continue…** on the completed run. Keep the proposed
`part-001` name and set **Absolute final step** to `6`. Verify the
path ends in `runs-001/1/DATA/restart.rsdat`. **Preview** should show
steps 2 to 6. Click **Start**. Do not select Replay, which would start
from the beginning.

![Recorded state and absolute endpoint](../rust/reports/studio07/screenshots/restart.png)

## 5 · Combine the history and draw the curves

In **Results**, select the continuation and choose **Join segments**.
Open **Copy numbers** for `joined-001`. Expect seven rows. Keep
`A(c)` selected and add `A(q)` and `A(c!1).A(q!1)`. Click **Plot**.
The two free-site traces coincide. The bound-site trace alternates
between zero and one.

![The three measured series after joining](../rust/reports/studio07/screenshots/joined-chart.png)

The elapsed times are in seconds in the table and microseconds on
the plot. This is the complete reference series for the recorded inputs.

| Time in µs | A(c) | A(q) | Bound |
|---:|---:|---:|---:|
| 0 | 3 | 3 | 0 |
| 0.3 | 2 | 2 | 1 |
| 0.6 | 3 | 3 | 0 |
| 0.9 | 2 | 2 | 1 |
| 1.2 | 3 | 3 | 0 |
| 1.5 | 2 | 2 | 1 |
| 1.8 | 3 | 3 | 0 |

To inspect the saved positions, select the real continuation `part-001`
in **Results** and click **3D…**. Follow the
[trajectory guide](studio-trajectory.md) for playback, group selection and
frame export. Its separate five-frame example uses the original `nItr`.
Return to the joined table for the next step.

## 6 · Export and verify

Choose **Export**, select CSV, SVG and PNG, **All columns** and
**Entire table**. Accept an unused directory in your working folder.
The directory number in the screenshot reflects a previous export of
the first segment. Press **Export** and verify the reported row count.

![Export choices and path](../rust/reports/studio07/screenshots/joined-export.png)

Open `counts.csv` in **Results → Open table…**. Check the final time
`0.0000018` s and counts `3,3,0`. Keep `counts.svg`, `counts.png` and
`provenance.json` together. Compare the [original exported CSV](../rust/reports/studio07/journey/joined/counts.csv)
and the directly rendered image below.

![Off-screen PNG with units, markers and legend](../rust/reports/studio07/journey/joined/counts.png)

## 7 · Compare two independent runs

For a second exercise choose **New experiment** in Simulation.
Select the edited input and the same coordinate file. Use a fresh
output folder, leave the final step blank, enter two replicas and
choose **Seed list** with `123,124`. Preview and start. The first
replica repeats the earlier stream. Do not include the earlier run as
a third independent experiment.

Open only the new batch folder. Choose **Copy numbers**, activate
`A(c)` and select **Compare runs…**. Confirm that only those two
replicas are checked and choose **Mean, SD and SEM**. In Analysis,
show the mean with the band you intend to report. Two replicas illustrate
the controls. They do not establish scientific convergence.

![Example of the mean with a sample SD band](../rust/reports/studio07/screenshots/ensemble.png)
