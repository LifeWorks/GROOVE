# Compatibility with NERDSS after the original rewrite

The [original acceptance](FINAL_ACCEPTANCE_REPORT.md) and [maintained CPU
packages](reports/9ack/README.md) predate this increment. The [new reference](reports/9acl/README.md)
is a development snapshot. Use the [tracking register](UPSTREAM_TRACKING.tsv)
to distinguish completed and pending work.

## Reference behavior

The optimized solver changes orientation sampling, Gaussian draws, pair
ordering, loop acceptance and the spherical search. A matching seed alone
does not imply identical time histories across these implementations.
Use the legacy-stream binary only for its declared controls. Ordinary
reference output and the Rust deterministic stream remain separate.
The established Rust corrections and original checkpoint formats remain
part of the compatibility contract.

## Incremental checks

The new coordinate reader, model-directory options, schedule controls,
state histograms, numerical settings, reaction changes, JSON continuation
and MPI output are tracked separately. Each completed item needs its own
revision and evidence. Earlier PBS results only count for their recorded
scope. The [original distributed contract](mpi/README.md) distinguishes
deterministic workers from independently advancing ranks.
