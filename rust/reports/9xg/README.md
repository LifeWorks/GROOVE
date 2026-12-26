# Independent guards introduced across two additions

[367094](receipts.tsv) at [38df6384](queue.tsv) passed all
[30 rigid edit tests](367094.log.txt). The original
[367024](../9xf/367024.log.txt) required a different guard to fail like
a repeated identical switch. The [test](../../tests/rigid_rates.rs)
retains both duplicate-source rejections for a1 and a2 and adds
the positive case.

The D addition declares a fast free a2 transition. The E addition
introduces a slower rate on that same target when a1 is free and U.
In the same initial geometry D alone switches at step one. Adding
E selects the new rate and a2 stays U. Native and serial origins
agree on the outputs. Direct and sequential additions yield identical
native snapshots. #465 addresses the validation assumption. #466
addresses a switch supplied without a new template.
