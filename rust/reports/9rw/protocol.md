# Shared free, contact and binding labels

Repeat all [9rq inputs](../9rq/README.md) with MIXED_CHANGES=2.
Replace the three labels up, down and bonds wherever present by the
same net label used by the contact conversion. Keep both binaries,
all model values, positions, four seeds, two geometries and ten cuts.

Check the initial value separately. The first declaration sets it.
A free change to state zero initializes the label from the number
of B copies. All other first declarations use zero. Compare the new
total with the sum of contact changes, free events and current bonds
after adjusting this initial value. Keep all original disagreements.
In Rust, store the shared value for original readers and restore
each independent counter on reimport. Exercise both markers and
unmarked files. Keep cases with several possible decompositions
separate from those with unique initial and final state constraints.
