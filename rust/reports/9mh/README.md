# Explicit plane encounter targets

Solver `c42403da` stores the product state on each encounter. The
initial state is the only substrate. The product can be any other
declared state of the plane site. A conversion still leaves no bond.
Both serial species numbers and restored contact checks now use the
selected product index. When a second catalyst is added, a point
already converted by the parent retains its original state and label.

[347434, 347438 and 347440](receipts.tsv) passed 19 directed cases,
853 serial tests and 742 functional tests respectively. The directed
[tests](../../tests/coupled/plane_rates.rs) cover two molecule orders,
distinct, shared and omitted labels, edits targeting one catalyst,
a parent selecting the third declared state and a mislabeled restart.
See [9mi](../9mi/README.md) for the original program and MPI comparisons
and [9mj](../9mj/README.md) for joint label attribution.
