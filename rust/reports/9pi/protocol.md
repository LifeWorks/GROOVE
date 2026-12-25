# Independent point population origins on real MPI

Use four fixtures with repeated parent-dependent creation and
removal, partial removal and birth, independent immigration with
a shared source and sink label and an empty population. Use seeds
1, 17 and 123 and cuts 1, 3 and 6 of eight steps. Keep the same
distributed seed per comparison. The native and RX1 files are
written by the deterministic serial solver at the indicated cut.

At each of 36 cuts compare native import on one and four ranks with
RX1 on two hybrid ranks. On the four-rank run apply hierarchical
balancing. Restore its middle manifest on four ranks and on two
hybrid ranks. Compare the full per-ID positions, types and states,
the set of live IDs, allocation cursor, births and removals, counts
and named totals. Require contiguous new IDs after the cursor even
when all old IDs retired. Verify the incoming serial cumulative counts
and an NRDM4 manifest for every step. Compare outputs only on common
segments. Do not require independent advances to match the serial
random sequence.
