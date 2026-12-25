# Two-site serial RX1 handoff

[Issue #287](https://github.com/LifeWorks/GROOVE/issues/287) affected
serial restarts of a single two-site template carrying RX1. The C++
reader at `2ec65a1` loads that optional record for two-site assemblies
as well as wider bodies. The [protocol](protocol.md) retains both
[9iy](../9iy/README.md) reference builds.

| Build | PBS | Before | After | RX1 checkpoints | Untagged two-site pairs |
|---|---:|---:|---:|---:|---:|
| Original diagnostic plus the single reader change | 335853 | 134/144 | 144/144 | 1,080 | 6/16 |
| Tracked sources | 335854 | 48/144 | 48/144 | 1,080 | 0/16 |
| Tracked sources plus temporary #105 and #106 diagnostics | 335854 | 134/144 | 144/144 | 1,080 | 6/16 |

Each row covers 72 starts with two cuts. The two diagnostic output
tables match byte for byte, as do their per-cut records. All ten newly
matching returns involve both creation and loss. Removing only the
optional record from the two-site inputs restores the original decisions.
The [paired files](paired.zip) preserve one example and the isolated
patch. Native restarts, Rust reimports, C++ imports and fresh comparisons
remain unchanged. Keep the standard 48/144 result separate. The change
does not correct the original sink selection.

See [the original job](335853.log.txt), [the clean build](335854.log.txt),
[receipts](receipts.tsv), [summary](summary.tsv) and
[reproduction steps](../../TESTING.md#two-site-rx1-handoff).
