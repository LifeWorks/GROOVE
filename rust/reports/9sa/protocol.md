# Return shared labels to the original readers

Use MIXED_CHANGES=2 with the [9rw inputs](../9rw/README.md), checked
against their 9rq counterparts. Apply the [same reader comparisons](../9rt/protocol.md)
at all 576 nonterminal cuts. Preserve both refusal reasons from 9ry
(216 ambiguous and 8 overlaps), including their exact cut and message.
Read all 576 C++ and 576 independent Rust cuts, plus the 352 immediate
rewrites. Require each original reader's self restart and restart from
the immediate rewrite to agree on all subsequent frames, including the
single shared label and GSL stream. Retain independent differences from
uninterrupted runs in the same ledger, for each of the three writers.
