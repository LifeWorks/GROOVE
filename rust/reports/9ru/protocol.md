# Decode all changed fixed-population checkpoint digests

Select every affected row of rules.tsv, pairs.tsv and snapshots.tsv
from [the 9rp column inventory](../9rp/README.md). This includes
five lists of history digests and five lists of snapshot digests,
plus the explicit-state control. Verify both original table hashes.
For each changed row compare every checkpoint in order, record the
members of every group, their owner, positions, types, states, labels
and history records, then test the explanation from [9rc](../9rc/README.md).

Rebuild each original rules-table history digest from the sorted
encounters, each snapshot digest from the actual manifest, rank files
and JSON, and each explicit-state total from all ranks. Require that
the earlier list minus exactly the stale records with an occupied
peer equals the later list, with the same distances and weights. Keep
every other field and every complex image unchanged. Include both
ends' owners, the removed peer's actual partner and all time indices.
Do not alter the strict table comparisons.
