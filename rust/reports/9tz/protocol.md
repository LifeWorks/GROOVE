# Fixed soluble origin, new membrane classes and a rate change

Use eight seeds (1, 2, 3, 4, 7, 11, 19, 123) with a soluble A+B pair.
Start from a step-one native or serial text snapshot. Add four C
lipids with a free change and a mixed A+C bond. Then add four D
lipids with a planar C+D bond. Disable the long lifetime of A+B with
a rapid release rate and slow the mixed capture independently.
Use one edit at a time and also supply the last two edits together.
Check preservation of cumulative bins, free labels, all centers,
native and serial returns. Compare the actual writer files at each
successive stage, including immediate writes.

Distribute the original step-one snapshot with a common new seed.
Apply both additions and rate changes on the corresponding absolute
steps. Include a zero-duration save. Compare immediate and later
results from one rank, four ranks, and two ranks with two workers.
Verify class changes on each step including repeated endpoints. Check
C and D on the lower face, old centers at entry, the single free
conversion per C, counts, and another checkpoint after the rate edits.
Do not compare independent serial and distributed random streams after
the import.
