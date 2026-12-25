# Migrating a rigid partner with an inherited release action

[346808 and 346812](receipts.tsv) used solver `38b8db15` and driver
`f19e3a17` for the short and full conditions. The [128 segments](compact/additions.tsv)
match byte for byte, including transport counters. The [448 saved steps](compact/cuts.tsv)
agree on all component digests, retained contacts and bonds. Input
identities differ after the first addition, as expected. Each started
from the same unmodified parent.

[The eight schedules](summary.tsv) include a bound start and competing
additions for each volume and each state of the auxiliary site. The new
partner is D for U and E for P in all four immediate free starts.
Introducing E later changes the physical experiment. For example, in
the box with state P no association is observed during that shorter
window. Within each schedule the redistributed continuation agrees
with the same one-rank control.

The repeated layouts include nine cross-owner associations and 18
migrations of linked members per spelling. The driver checks counters,
partner IDs, owner changes, clocks, free-site order, merged structures
and changes of rank count. See [reproduction](../../TESTING.md#shared-catalysts-on-rigid-additions).
