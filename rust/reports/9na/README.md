# Retaining the previous encounter at a new substrate

The reference tracks the separation and weight by both free sites.
Solver `8bcc34e7` preserves the encounter when the same catalyst can
act again. A zero on-rate still retires it. [347847 and 347849](series/receipts.tsv)
now agree with C++ 316507 on every import and both returns for the
72 starts under #362 and #363. All 288 native and 288 serial cuts
agree. See [check.py](check.py) and the [state counts](summary.tsv).

The slow histories remain in P, while disabling and reopening the
channel allows the second visit and leaves Q. The original [9mz
coverage requirement](../9mz/protocol.md) for R is therefore unmet,
even though both implementations agree. Preserve this result separately
from the [different-rate case](../9ne/README.md). [347845](receipts.tsv)
failed one directed test involving a serial file of ambiguous origin.
[9nb](../9nb/README.md) records the separate input correction.
