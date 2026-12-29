# ioNERDSS work remaining for GROOVE 0.5.0

[Audit](IONERDSS_FEATURE_AUDIT.md) · [Matrix](IONERDSS_FEATURE_MATRIX.tsv) · [Acceptance](IONERDSS_DEFINITION_OF_DONE.md)

Verified 39/44 mandatory contracts, 150/173 weighted points (86.7%). 5 mandatory contracts remain, worth 23 points.

All open rows below block delivery. E requires an exercised external interface. P0 covers critical paths, P1 covers standard workflows and P2 covers narrower checks. See the matrix for current findings, source paths and receipts.

## P0

| ID | Work | Points | Closure condition |
|---|---|---:|---|
| A09 | Lazy SimulationData and typed queries | 6 | Single and list selectors, missing tables, raw histories, cumulative windows, tracked types, identical shapes and values |
| P05 | CPU and parallel candidates | 4 | Independently install and exercise all candidate packages, Rayon, direct, rsmpi, hybrid and restart |
| P08 | Documentation and final acceptance | 5 | Verify examples, reports, archive checksums, issues, frozen revision, evaluation and no open delivery gate |

## P1

| ID | Work | Points | Closure condition |
|---|---|---:|---|
| P04 | Offline Python and visualization distribution | 5 | Clean offline environment, wheel metadata, installation, serial independence and real optional feature tests |

## P2

| ID | Work | Points | Closure condition |
|---|---|---:|---|
| P06 | Finite timings | 3 | At most six tasks, warm-up and three measured runs, same inputs and hardware, no timing correctness shortcuts |

## Separate disclosures

- M09 (H) Specialized optional prediction sidecar. Non-default component outside the standard upstream installation. No independent evidence.
- M10 (H) Specialized reconstruction scripts. No top-level export, website API or maintained tutorial entry and no independent evidence.
- F01 (F) Retired examples and internal tools. The retired examples point to tutorials. Developer-only code is not an application API.

To refresh this view after updating evidence, run `python3 -B rust/tools/io_coverage.py --git --write`. The script checks the register structure and paths. Reviewers still have to evaluate the actual results.
