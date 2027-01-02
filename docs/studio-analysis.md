# Analyze a time series or ensemble

For a completed parameter study, open **Experiments → Compare**. [Review the saved columns](experiment-review.md#open-the-study-in-studio) and verify the replica behind a point. The procedure below covers individual runs and batches.

[Tables](studio-results.md) · [Charts](studio-plotting.md) · [Numerical CLI and Python](analysis.md)

## Compare independent experiments

1. Open the parent of the numbered replicas and select a completed
   run in **Results**. Choose **Copy numbers** and the field of interest.
   Verify **Active field** before starting the comparison.
2. Choose **Compare runs…**. Use **Same batch** or select individual
   runs. Check the number of selected runs and their seeds. Confirm
   independence for old data without receipts only when you have
   verified it from your own records.
3. Choose **Mean, SD and SEM**. Inspect the individual columns and the
   mean in the resulting table. Open **Analysis**, select the mean,
   and choose the band appropriate to the question.

![Mean and standard error shown for the selected field](../rust/reports/studio07/screenshots/sem.png)

Use two or more comparable, independent starts. A continuation and its
parent are the same experiment. Equal effective seeds, linked files,
missing columns and unequal printed time grids are grounds to stop.
The operation uses matching saved samples in their original order.
There is no interpolation or silent row removal. Check model parameters,
units and sampling schedules before combining different studies.

At each time, the mean is the arithmetic average. Sample standard
deviation divides the sum of squared deviations by `n − 1` before
taking the square root. The standard error of the mean is the sample
SD divided by `√n`. These are different summaries. An SEM band is not
a confidence interval. Use **All columns** when exporting individual
replicas alongside the estimates.

## Other projections

* Select several count fields in a single run and choose **Sum selected**.
  The sum is a column operation. Ensure the fields represent distinct
  quantities if you intend to count molecules.
* **Composition** counts complexes of a given composition. **Complex
  sizes** reports the largest size and mass-weighted mean. For size
  counts `N(s)` the latter weights each size by `s N(s)`. For a snapshot,
  set **Frame** under **Frame and type…** and choose **Size distribution**.
  Frame 1 is the first stored frame. A blank field selects the last.
* Enter the exact tracked molecule under **Type** in a multi-type
  history. Choose **Matrix** for the cumulative transition matrix.
  Rows identify destination sizes and columns identify source sizes.
  Supplying both **Window (s)** endpoints requests the difference
  between the selected cumulative snapshots. Inspect the reported
  inputs and method before interpreting the difference.
* Choose **Lifetimes** for the stored lifetime observations of the tracked
  molecule. Use a cumulative history with blank bounds. A separate
  lifetime sample is not a new replicate of the full simulation.

Check [the stored record](studio-export.md) for the source and method.
Use Python or a specialist program for unsupported custom estimates.
