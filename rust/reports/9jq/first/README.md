# First on-demand integral comparison

[338145](338145.log.txt) read the first 54 published values of the
running 336508 calculation. The [snapshot](rows.zip) preserves all
completed samples with their direct evaluation time, the four
[active histories](history.tsv), initial request pairs and source
manifest. A partial pair may still be in progress. This snapshot
does not certify a complete continuation.

All 54 [rows](integrals.tsv) have an absolute difference below
1.1 × 10⁻⁵ against both [Rust](../../9hq/README.md) and the
[independent refined integration](../../9hr/README.md). The respective
maxima are 5.367276 × 10⁻⁶ and 5.367278 × 10⁻⁶ at index 32, rounded
up. Each comparison uses the original radius and a recorded k of
250,000. The initial four available values are excluded from the
new sample count.

[338145](queue.tsv) used `3ba22c10`, which displaced the older
grid entry point (#304). `aebde0dd` restored that script exactly
from `c345ffee`. Use the distinct `plane_requested.pbs` driver for
snapshots. [338221](review/338221.log.txt) failed to extract the
second archive from the isolated working directory (#305).
[338266](review/338266.log.txt) with `bff2bca1` reproduced both
tables from Git after fixing the path resolution.

From the repository root, run
`python3 -B rust/reports/9jq/check.py rust/reports/9jq/first/rows.zip | diff -u rust/reports/9jq/first/integrals.tsv -`.
For PBS use the corrected [arguments](review/queue.tsv). To capture a
later snapshot use `ROW_JOBS=336508` in place of `ROW_ARCHIVE=first`.
For a chain, pass the original and continuation job numbers separated
by a colon in start order. A new snapshot must retain all earlier rows.
