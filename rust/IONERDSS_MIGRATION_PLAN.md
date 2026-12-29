# GROOVE 0.5.0 integration plan

## Milestone complete

The [installed evidence](reports/io05/delivery/) and [assessment](IONERDSS_FINAL_ACCEPTANCE_REPORT.md)
cover stages 1 through 9. All required checks passed, including the
external interfaces. The maintainer approved [v0.5.0](releases/v0.5.0.md). Keep the
reference at ioNERDSS 2.2.5 and preserve [the unsupported cases](IONERDSS_REMAINING_WORK.md).
The schedule below is retained for provenance.

[Audit](IONERDSS_FEATURE_AUDIT.md) · [Progress](IONERDSS_REMAINING_WORK.md) · [Acceptance](IONERDSS_DEFINITION_OF_DONE.md)

Work from `feature/ionerdss` and preserve the CPU solver and the historical
commands. Interface work deliberately follows the scientific contracts.

| Stage | Deliverable and gate |
|---|---|
| 1 | [Inventory](reports/io05/audit/README.md), pinned reference, contract matrix and weights. Complete at 397ca98d plus the register. |
| 2 | [Architecture](IONERDSS_ARCHITECTURE.md), [dependency decisions](DEPENDENCY_STRATEGY.md), import and packaging boundaries. |
| 3 | Share the native reader. Implement A08–A11, M02–M03 and X03–X07. Check exact counts, typed histories, editing, replication, failed attempts and restart separately. |
| 4 | Expose the native commands and preserve legacy entry points (P01). Use a shared backend for V02 and data conversion. |
| 5 | Add P02–P04. Exercise M04–M08, N01–N03, V01 and V04–V07 via installed optional interfaces. Preserve Python class identity as required. Verify numerical values and real artifacts. |
| 6 | Check changed contracts with focused PBS jobs. Compare Rust, Python and direct files. Include a notebook and real shell workflows. |
| 7 | P06 uses at most six fixed workloads, two full comparisons and four measured analysis optimizations. Preserve each warm-up and three measured trials. |
| 8 | Build P05 CPU, parallel and offline candidates plus the optional Python artifacts. Verify in clean directories, with matching MPI implementations. |
| 9 | Complete P08 and the user guides. Freeze a commit, run one integrated regression, reconcile evidence and publish the development report only. |

Overlapping stages may share one build and select different tests. Preserve
failed outputs. An accepted item only reopens when changed code affects
its contract or new evidence identifies a defect. A new mandatory item
needs an upstream entry, reason and explicit gate. New upstream releases
remain review candidates for later work.

Use the six queues in [TESTING](TESTING.md#queue-selection), with no fixed
order. Save unmodified outputs under `target/pbs/<job>.bcm11` and retain
portable logs in reports. Track the reproduction, test, pushed fix and
English resolution for each distinct defect. Keep the branch separate
from main and leave tags and publication to the maintainer.
