# Per-step point events across MPI owners

[359607, 359609 and 359610](receipts.tsv) passed 69 space tests,
940 serial and 819 release checks at `5cc82393`. Counts overlap.
For a model with multiple bond classes the dimer owner records a
new bond once and the owner at release records the break. A transfer
between owners adds no event. Existing single-class files keep their
headers. The new [reader](../../src/bin/nerdss-data/domains/changes.rs)
checks the class totals even at unsampled steps, global dimer balance
and sampled ownership. See the [live comparison](../9tx/README.md).
