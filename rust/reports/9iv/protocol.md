# I05 and P9 spatial rigid additions

Use a three-species parent with two competing products, the shared-both
centers and seed 123. Test a reflecting box and a sphere, both with
ordinary two-site competitors and with stateful, wider species. Place
16 D and 12 E members by stable ID. Include reactions between new
particles and reactions with the parent. Record every frame and save
at every step. Keep a weak initial encounter in the ordinary parent
and use the original active rates in the wider cases.

Compare the parent on one and four ranks. At step 1 edit the A–B rate,
append D, append E and restore the A–B rate. Compare a direct resume
with the complete file list, a hybrid resume, and immediate saves after
each prefix, changing the grid each time. Also run through step 4 with
D alone before adding E. Check a further cut after both edits.

Require equal physical outputs for the same interval and addition times.
Check merged poses and every reciprocal endpoint, event histories,
counts, size histograms, observables, final CIF, transitions and saved
component records independent of rank. Preserve existing poses on each
extension. New types begin their transition clocks at the insertion
step. Verify that inserted members actually take part in bond changes.
Record all outcomes including failed comparisons. Timings do not enter
the decision. Treat ordinary movement and repartition separately.

Use [9iq](../9iq/README.md) for rate-only controls and [9iu](../9iu/README.md)
for conditional cuts. These spatial runs use independent streams. Keep
the serial add-file and cross-language controls separate.
