# Successive conversions at the same plane site

Solver `ef7446d9` accepts intermediate substrates and a branch at each
visited state. Every noninitial product has a unique predecessor state
and each catalyst still declares one irreversible conversion and one
reversible adapter link. Several catalysts can take the same edge.
The rules can appear in either order. Reject ambiguous paths, cycles
and unreachable substrates. Only the initial state can bind the adapter.

Use the actual source state to build contact lists and serialize the
active reaction indices. A pending contact in an intermediate state
can survive a cut. A consumed contact uses its predecessor state when
checking an original restart. Attribute a conversion to every visited
state on the path, allowing multiple credits to a shared observable.
A point may advance by at most one state in each step.

[347540, 347547 and 347549](receipts.tsv) passed 24 directed, 859 serial
and 747 functional checks. The [directed cases](../../tests/coupled/plane_rates.rs)
cover successive steps, independent suspension and multiple labels.
See [9mo](../9mo/README.md) for the numeric differences in original runs.
