# Scientific checks for the desktop

[Model](NATIVE_MODEL_EDITOR_REPORT.md) · [Simulation](NATIVE_SIMULATION_MANAGER_REPORT.md) · [Readout](NATIVE_ANALYSIS_REPORT.md) · [Figures](NATIVE_PLOTTING_REPORT.md)

## Comparison rules

Use matching model text, profile, coordinates, explicit seeds and
endpoint for deterministic checks. Count rows and ordered histories
are exact. State comparison uses original bytes. Stochastic checks
retain the established stream and independence rules. A second
automatic seed is a check of stream selection, not an estimate of the
distribution. The simulation kernel, reaction mechanism, RNG, checkpoint
codec and parallel source algorithms are outside this change.

| Operation | Comparison | Result |
|---|---|---|
| Edit and check | Compare before and after bytes. Check zero and valid iteration counts with the core parser. | [378727](reports/studio07/editor/), [378774](reports/studio07/journey/). Original unchanged, new file changes one value. |
| Seed and run | Two fixed-seed CLI launches vs GUI starts, repeated seed 123 and exact state. | [378742](reports/studio07/run/), [378774](reports/studio07/jobs/378774.log.txt). Counts, observables, composition histories, transitions and final state identical. |
| Independent starts | One seed per replica, no duplicate effective stream, explicit record readback. | [378774](reports/studio07/journey/receipts/). Distinct nonzero generated seeds. 0 and 4357 rejected as a pair. |
| Monitoring and cancellation | Last complete count time divided by step length. Wait for actual terminal state. | [378714](reports/studio07/jobs/378714.log.txt) shared Python helper, [378782](reports/studio07/standalone/) active progress and cancellation. |
| Native continuation | Match the staged state to its parent and the final state to an uninterrupted run. Three tables joined using saved boundary samples. | [378774](reports/studio07/journey/checkpoints.sha256), [378780](reports/studio07/upgrade/). Same-version 2 → 6 and prior-release 2 → 4 identical. |
| Summaries | Check full matched time rows, per-replica columns, n, sample SD and SEM using the CLI and Python standard library reference. Preserve errors for misalignment. | [378762](reports/studio07/analysis/), [378765](reports/studio07/jobs/378765.log.txt) core tests. The first 378759 verifier assumed a free site was a whole monomer. [#694](https://github.com/LifeWorks/GROOVE/issues/694) records the correction and original input. |
| Advanced tables | Independently verify size, subunit and free-site balances. Compare lifetime records and the transition orientation with the data program. | [378762](reports/studio07/jobs/378762.log.txt), [378766](reports/studio07/explore/). Exact count tables and full 500 × 500 matrix checked. |
| Chart and CSV | Compare source rows, series identity, seconds, µs transform and actual projected coordinates. Check PNG colors and locations independently. | [Verifier](pbs/native_plots.py), [378774](reports/studio07/journey/joined/). The two free-site traces coincide and there are seven samples, one every 0.3 µs. |

## Cross-client control

[PBS 378835](reports/studio07/jobs/378835.log.txt) loaded the actual
0.6.0 Qt outputs from 378602, the 378794 installed desktop and the
0.7.0 wheel upgraded in 378816. The [reader](pbs/native_crosscheck.py)
compares the deck, template and coordinates first. The seed-123
checkpoint after step 4 matched across five outputs, as did the PDB
frame. The Qt run, both direct versions, the Qt test's own CLI control
and the native join agree on all three complete histories. The original
five-point Qt table is also the exact prefix of the seven-point native
run. All ten native exports match their numerical references. PyO3 and
the independent standard-library calculation agree on a mean of 2.5,
sample SD 0.7071067811865476 and SEM 0.5 at 0.3 µs for seeds 123 and 124.
The installed comparison in [PBS 378853](reports/studio07/delivery/readback/crosscheck.log.txt)
repeated these checks against the [frozen desktop](reports/studio07/delivery/desktop/)
from 378837 with a newly installed Qt client and wheel. The public
`groove.ensemble` DataFrame matched the entire seven-row estimate
sequence including the field name and replicate count. The
[exported ensemble](reports/studio07/delivery/desktop/ensemble.csv)
contains both input values alongside each estimate.

The [same-version state digests](reports/studio07/delivery/desktop/checkpoints.sha256)
and [upgrade digests](reports/studio07/delivery/desktop/upgrade.sha256)
are separate comparisons. Step 6 uses the edited deck. Step 4 uses the
unmodified one. The older solver, new CLI, native continuation, Qt
launch and Qt control agree byte for byte on the 8,239-byte state at
step 4, final PDB and three joined series. No new seed was supplied on
continuation. The rejected fixed-center orientation documented in
[#700](reports/studio07/placement/) was kept as a negative control and
reproduced on both versions. The independently generated seeds used
solver placement. Neither of these small demonstrations measures
ensemble convergence.

References for the optional desktop and Python adapters include the
[0.6.0 Qt interactions](reports/studio06/desktop/) and [installed readbacks](reports/studio06/delivery/readback/).
The [compatibility boundary](NATIVE_STUDIO_COMPATIBILITY.md) keeps
rendering choices separate from numerical semantics. Final installed
comparisons use the same solver input and numerical data. Differences
in colors or widget layout cannot qualify a numerical discrepancy.
