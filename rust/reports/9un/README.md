# Adding binding rules between existing compartment templates

Solver `526c30a6` accepts new reversible site bindings for residents
on the same side, including a batch with new passages. Supply a full
reaction with a contact distance. Rates for an existing reaction
remain a separate edit. The combined product count must equal the
original count plus the number of newly compiled products. This
keeps earlier encounters attached to the same channel.

[Serial CI](361278.log.txt) passed 947 tests and the [release build](361283.log.txt)
passed 826 functional tests. These include an initial-cut binding
enabled for the next step, an immediate stop, occupied partners,
native and text re-reads, and a rejected cross-wall connection.
See the [queue](queue.tsv), [receipts](receipts.tsv) and [exchange](../9uo/README.md).
