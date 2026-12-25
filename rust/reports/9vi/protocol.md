# Resident point bindings between batches of fixed IDs

Select `RESIDENT_TURNOVER=1` in the domain dimer addition job for
`SPHERE=0` and `1`. Test free and bound parents with and without
removal at seeds 1, 17 and 123. Put C and D on opposite sides of
the x partition and add their binding at time zero. Place E after
step three, activate RE separately, place F after step six and
add EF. Disable CD and promote its release. Require a crossing
while CD is present, its absence after the release step and actual
losses in the removal cohort.

Check the live ID set at each step against creations and removals.
Only two new ID ranges may appear in the manifests. Compare merged
poses, partners and counts on one, two and four ranks with hybrid
runs, rebalance, separate files and direct application of the same
suffix. Start from both serial and native snapshots. Include
unchanged-step cuts and a final repartition at step ten.
