# All compartment wall cuts

Use [the nine-cut protocol](protocol.md) and the
[original parent](../9ko/README.md). [343082, 343119, 343127 and
343136](receipts.tsv) reproduce every native and Rust-to-C++ suffix.
The last three jobs exit 1. Of 1,728 imports, 26 fail at step 1.
[343217](imports/before.tsv) reproduces all 26 as invalid encounter
sites among the 576 cuts at steps 1–3. Each is on a step with both
entry and exit. The record retained by another body describes
the old type of a recently transmitted monomer.

[4744c399](review/queue.tsv) verifies the original encounter using the
old type, channel, mobility and survival before retiring it. The
[fixture](../../tests/fixtures/serial_compartment/swap.txt) comes from
342999 held-123-1.05-swap-3 at step 1. Its test includes a changed
survival that must fail, and native and serial re-export. The
[serial](review/343319.log.txt) and [functional](review/343329.log.txt)
suites pass 806 and 696 cases respectively, including the earlier
sphere and wall tests. These groups overlap. [343336](imports/343336.log.txt)
started before the parent was complete and stopped without comparing
any imports. [343414](imports/after.tsv) verifies all 576 after
343302 completed.

[343509](archive/343509.log.txt) at `8c4746fc` reconstructs the
[wall results](archive/summary.tsv) and [all cuts](archive/restarts.tsv).
343302 and 343312 reproduce the 192 wall and 96 centered cases of
9ko. [343438, 343421, 343425 and 343432](review/receipts.tsv)
repeat every cut. All 1,728 native checkpoints and trajectories
match exactly. Both exchange directions reproduce every count, type,
generator and final XYZ. The complete returned C++ trajectory matches
exactly on all 1,728 cuts. Of the C++ imports, 1,712 match every printed
coordinate and 16 differ by at most 0.000001 nm. The corrected and
original tables agree outside the 26 previously rejected import legs.
Of 1,728 cuts, 359 are on transfer steps, 62 on steps with both
directions and 1,206 have a bond. Retain [#316](https://github.com/LifeWorks/GROOVE/issues/316)
and all original exit codes.
