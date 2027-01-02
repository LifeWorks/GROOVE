# Analyze a run

For [several counts from a frozen experiment](experiment-review.md), start at the study root. Each independent replica contributes once per saved row and column. Multiple headings or resumed segments do not increase n.

Use [grouped comparisons](experiments.md#statistical-contract) to join the segments of each trajectory before computing condition means. The [tutorial](experiments-tutorial.md) includes the raw counts and a hand calculation.

[GROOVE Studio](README.md#groove-studio) · [Installation](getting-started.md)

[Command reference](cli-reference.md) · [Python API](python-api.md) ·
[Detailed reader behavior](../rust/DOWNSTREAM.md) · [Plots](visualization.md)

Use [Studio tables](studio-results.md) and [ensemble analysis](studio-analysis.md)
to work without a script, or use the commands below on saved files. The native reader requires neither Python
nor a simulator process. The older `nerdss-data` entry point is still
available. The [example](examples/workflow.sh) uses a small recorded
model with an independently known count series.

## Check one result first

In a fresh copy of [the replay directory](../rust/tests/fixtures/sites/replay/),
with `groove` on PATH and two CPU slots, run these lines in Bash or Fish.
Use a compute allocation on Kodiak.

```bash
groove batch start model.inp -c coords.txt --out replicas --indices 1,2 --seeds 123,124 --jobs 2 > started.json
groove inspect --json replicas > runs.json
groove analyze counts --column 'A(c)' replicas/1/DATA/copy_numbers_time.dat > counts.csv
groove analyze histogram --composition 'mono:A=1' --composition 'dimer:A=2' replicas/1/DATA/histogram_complexes_time.dat > composition.csv
groove analyze sizes replicas/1/DATA/histogram_complexes_time.dat > sizes.csv
groove analyze transitions --type A replicas/1/DATA/transition_matrix_time.dat > transitions.csv
groove analyze lifetimes --type A replicas/1/DATA/transition_matrix_time.dat > lifetimes.csv
groove analyze ensemble --column 'A(c)' replicas/1/DATA/copy_numbers_time.dat replicas/2/DATA/copy_numbers_time.dat > ensemble.csv
```

For seed 123 the five samples are 0.3 µs apart. A molecule can still have
a free c site while its q site participates in a bond.

| Quantity | Saved values in order |
|---|---|
| Free c sites `A(c)` | 3, 2, 3, 2, 3 |
| Free q sites `A(q)` | 3, 2, 3, 2, 3 |
| Current c–q bonds `A(c!1).A(q!1)` | 0, 1, 0, 1, 0 |
| Isolated A monomers from the histogram | 3, 1, 3, 1, 3 |
| A dimers from the histogram | 0, 1, 0, 1, 0 |

Two checks apply to this particular run. The molecule balance is
**monomers + 2 × dimers = 3**. The c-site balance is
**free c sites + current c–q bonds = 3**. At the last sample there are
no dimers left, although `nAssocSuccess` in `bound_pair_time.dat` records
two cumulative associations. Derive the balances separately for other models.

In a direct run, the data files are immediately under the path given
to `--out`. A batch places them under each index in `DATA` and keeps
its input and run record one directory above them.

## Which files belong together?

| Source | Operation | Meaning |
|---|---|---|
| Output from ranks of the same simulation | `counts` or `histogram` with all rank files from one segment | Sum contributions on corresponding rows. Keep the full set and rank IDs. |
| Successive restart intervals | `join counts` or the [matching segment reader](../rust/DOWNSTREAM.md#joining-consecutive-restart-segments) in chronological order | Reconcile the shared boundary according to that file type. Preserve genuine repeated printed times. |
| Independent replicates | `ensemble` on one complete count table per independent stream | Align identical time grids and named series, then report sample size, mean, sample standard deviation and standard error. |
| Saved geometry | [Conversion guide](../rust/DOWNSTREAM.md#converting-a-trajectory-frame-to-pdb) or [trajectory tools](visualization.md) | Select a saved frame, or export playback. Keep the original box, input and time step. |

When more than one rule applies, reduce rank contributions first, join
segments per replicate, then estimate across replicates. A single trajectory
split into many directories is still one sample. An ensemble requires
at least two distinct inputs and consistent time and column identities. The standard
error is the sample standard deviation divided by the square root of the
number of independent observations. The tool cannot determine whether two files came from identical
random streams. Check [run provenance](reproducibility.md) first.

## Interpreting a table

- `sizes` uses saved histogram compositions. A mass-weighted mean weights
  each complex by its counted size. An empty selection has no mass.
  [Reader conventions](../rust/IONERDSS.md) cover filtering, units and empty states.
- Transition histories are cumulative. The last saved matrix describes
  the accumulated history. A window subtracts the first included snapshot
  from the last included snapshot. Do not add snapshots or align by the
  histogram index. Output frequencies may differ.
- Select a tracked type explicitly for multi-type data. [The two-type
  control](../rust/reports/io05/analysis/) separates two 16 × 16 matrices.
  Stacking their rows would produce a different statistic.
- A disabled transition schedule can coexist with valid counts and
  histograms. Python exposes empty histories. An explicit request for
  unavailable statistics fails. A missing lifetime sample is distinct
  from a measured lifetime of zero.
- Use [the numerical definitions](../rust/IONERDSS.md#use-the-rust-commands)
  for probabilities, symmetric splitting and free energy. Preserve times,
  labels, undefined entries and the temperature with an export.

The [notebook](examples/analysis.ipynb) reads a saved copy without starting
the solver. See [standalone installation](python-installation.md) and
[the measured comparison](../rust/IONERDSS_PERFORMANCE_REPORT.md) for the
cost of typed Python results.
