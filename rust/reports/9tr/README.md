# Full cached replay of the new planar exports

[358953](358953.log.txt) counts 708 entries in the headerless control
and verifies every query against its rate and radius. Keep the original
[9sh log](../9sh/354632.log.txt) with the count error tracked in
[#432](https://github.com/LifeWorks/GROOVE/issues/432).

[359004](359004.log.txt) ran solver `7bd4f5ba` and driver `afc09e67`.
The C++ interpolation reads [994 measured values](rows.tsv), adding
exactly the 286 direct integrals of [9jq](../9jq/terminal/integrals.tsv)
to the 708-row table. Across [3,720 queries](requests.tsv) none
requested the other 62 indices. There were 1,724 queries for the
original-rate returns, including 290 distinct indices at 250,000.

All [32 parent and restart comparisons](parents.tsv) retain the 9sh
export digests, including eight PB1 markers. The matched controls
and all 16 original returns agree with Rust on counts, final XYZ and
the seven following MT states per case. The [224 XYZ frames](frames.tsv)
from steps 4–10 match exactly across C++ and both Rust paths, with
the redundant terminal C++ frame removed only after a byte check.
The lookup trace, trajectory, final coordinates and count files for
each original-rate return match 9jq. No changes to the candidate
restart files or the production solver were needed for this replay.

The [protocol](protocol.md) still uses a diagnostic reference reader.
Keep the [16 unmodified timeouts](../9fp/timeouts.tsv) under
[#222](https://github.com/LifeWorks/GROOVE/issues/222) and the
[limited-table control](../9sh/README.md) as separate outcomes.
See [queue parameters](queue.tsv), [receipts](receipts.tsv) and
[reproduction instructions](../../TESTING.md#entry-probes-and-planar-returns).
