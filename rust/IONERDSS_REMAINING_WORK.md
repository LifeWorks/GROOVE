# ioNERDSS work remaining for GROOVE 0.5.0

[Audit](IONERDSS_FEATURE_AUDIT.md) · [Matrix](IONERDSS_FEATURE_MATRIX.tsv) · [Acceptance](IONERDSS_DEFINITION_OF_DONE.md)

Verified 43/44 mandatory contracts, 168/173 weighted points (97.1%). 1 mandatory contracts remain, worth 5 points.

All open rows below block delivery. E requires an exercised external interface. P0 covers critical paths, P1 covers standard workflows and P2 covers narrower checks. See the matrix for current findings, source paths and receipts.

## P0

| ID | Work | Points | Closure condition |
|---|---|---:|---|
| P08 | Documentation and final acceptance | 5 | Verify examples, reports, archive checksums, issues, frozen revision, evaluation and no open delivery gate |

## Separate disclosures

- M09 (H) Specialized optional prediction sidecar. Non-default component outside the standard upstream installation. No independent evidence.
- M10 (H) Specialized reconstruction scripts. No top-level export, website API or maintained tutorial entry and no independent evidence.
- F01 (F) Retired examples and internal tools. The retired examples point to tutorials. Developer-only code is not an application API.

To refresh this view after updating evidence, run `python3 -B rust/tools/io_coverage.py --git --write`. The script checks the register structure and paths. Reviewers still have to evaluate the actual results.
