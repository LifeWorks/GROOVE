# C++ planar histories and missing return rows

[336383](336383.log.txt) used solver `1d80ef3` and driver `666a8a9`
with the [registered inputs](protocol.md). The isolated C++ build
loads the [two completed reference grids](../9hs/README.md) and four
[original rows](../9hb/high.tsv). The [16 one-hour timeouts](../9fp/timeouts.tsv)
remain the verdict for the original stock runs in #222.

| Group | Exact prior C++ comparisons | Rust staged, direct and cut | Import and four edits | Return |
|---|---|---|---|---|
| Matched rates | 16 × 59 files | 16/16 | 16/16 | 16/16 |
| Original history | 8 × 34 parent files | 8/8 | 8/8 | 8 incomplete |
| Original release | No earlier C++ parent | 8/8 | 8/8 | 8 incomplete |

The eight new release parents agree with Rust through step 1 on counts,
trajectory and MT19937 state. Native edit and final digests reproduce
the earlier runs. The [2,036 requested values](requests.tsv) include
32 missing entries across eight distinct pairs for k = 250,000.
Both edit orders reach the same first missing pair in every seed and
parent. Each C++ return stopped with diagnostic code 75 at that point.
The [summary](summary.tsv) and [full results](parents.tsv) separate
these cases from the matched controls. [9jq](../9jq/protocol.md)
continues only the requests made by the C++ interpolation.

The [archive](returns.zip) stores the generator sequence for the
matched controls, then restart data, generators and expected outputs
for the original-rate returns. Rebuild the two-leg 9fp MT digest in
the recorded order using the meaningful 4,996 bytes of each state.
From the repository root run
`python3 -B rust/reports/9jo/check.py | diff -u rust/reports/9jo/summary.tsv -`.
For a new live comparison reuse the [job parameters](queue.tsv) with
the [selection criteria](scheduling/decisions.tsv), the original 9fp
directories and 316507. Keep the [completion receipt](receipts.tsv).
