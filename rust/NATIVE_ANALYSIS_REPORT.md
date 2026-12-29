# Native results and analysis

[Saved-data comparisons](reports/studio07/analysis/README.md) · [Large directory](reports/studio07/explore/README.md) · [Segments](reports/studio07/run/README.md)

## Implementation and checks

| User operation | Implementation | Acceptance evidence |
|---|---|---|
| Find runs and review status | [Project](studio/src/project.rs) uses `analysis::discover_until`, records saved data and parses run and segment receipts. Run snapshots stay separate from editable project inputs. | PBS 378742 and 378759 display state, seeds, log and source. PBS 378766 selects r0001, refreshes and loads r0000 in 1,944 saved segments. |
| Read and scroll tables | [Sheet](studio/src/table.rs) retains integer, signed, sparse and text columns. [View](studio/src/view.rs) scrolls in both dimensions with per-cell precision and original values on hover. | [378743](reports/studio07/jobs/378743.log.txt) checks signed observations, missing entries, repeats and sparse late frames. 378766 compares all 250,000 matrix values. |
| Compare starts and calculate estimates | [Results](studio/src/results.rs) accepts selected count columns and uses the same `ensemble` and `sum_columns` as the Rust data reader. | [378762](reports/studio07/jobs/378762.log.txt) checks exact times, individual counts, n, mean, sample SD and SEM for two real starts against the CLI and independent formulas. Core ensemble cases in 378765 reject linked inputs and mismatched grids. |
| Browse complexes | `Histogram::read_until`, `sizes` and `frequencies` give whole-complex counts, largest and mass-weighted size, and the distribution at a saved frame. | #694 corrected the test. 378762 compares frame totals to both site and subunit balances and the size CLI. Empty-frame semantics remain the reader's. |
| Transitions and lifetimes | `transition_snapshot` uses the same tracked type and cumulative file semantics as the CLI. Optional transition bounds select last minus first inside the interval. Lifetimes are cumulative. | 378759 and 378762 compare type A, 20 source sizes and nine observations. 378766 checks the 500 × 500 file. |
| Continue and join | [History](studio/src/history.rs) verifies a continuation chain before calling `join_segments` on counts, observables and histogram. | 378742 matches direct simulation through step 6, including the complete terminal checkpoint. 378743 checks repeated timestamps and divergent boundaries. |

## Data policy

Recorded seeds must describe independent starts. Equal effective seeds,
continuations and failed runs are ineligible. Older result directories
without seed receipts require an explicit user assertion of independence.
No automatic alignment, interpolation, silent sample removal or rebinning
is applied. The selected model, conditions and scientific comparability are
the investigator's responsibility. Numerical tables display the source
clock, including duplicate timestamps. A display filter does not modify it.

Reads and estimates run on worker threads. Changing the active load drops
its receiver. Directory and row readers stop cooperatively. A single
blocking filesystem operation or transition snapshot may finish before
its worker can stop. This keeps the desktop responsive. A complete opened
table is held while it is inspected. Projects deeper than five levels can
be opened at a closer ancestor. There is no general database or out-of-core
query service. Use the CLI for rank assembly and specialized analyses.
