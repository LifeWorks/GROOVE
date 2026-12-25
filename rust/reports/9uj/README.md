# New passages for existing compartment residents

Solver `c558c653` accepts a reversible passage between two existing
residents, or a new type opposite an existing resident. Include
`sigma` and both intrinsic rates when adding a passage. The model
retains the original transfer order and validates matching geometry,
distinct sides and unique partners across the entire list.
Existing bond and particle indices survive an edit at the same step.

[Serial CI](360862.log.txt) passed 945 tests and the
[functional job](360864.log.txt) passed 824. See the [queue](queue.tsv),
[receipts](receipts.tsv), [exchange histories](../9uk/README.md)
and [owner histories](../9ul/README.md).
