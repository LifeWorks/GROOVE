# Second on-demand integral comparison

[339739](339739.log.txt) captured 111 distinct direct samples at
k = 250,000 in 336508. All 54 [earlier rows](../first/integrals.tsv)
are unchanged. In the [combined set](integrals.tsv) all 111 meet
the 1.1 × 10⁻⁵ limit against both the Rust values and independent
refinement. The largest absolute differences occur at index 32,
5.367276 × 10⁻⁶ and 5.367278 × 10⁻⁶ respectively, rounded up.

[339781](review/339781.log.txt) regenerated both tables from the
[Git archive](rows.zip) at `ef270d49`. The [four request histories](history.tsv)
are still in progress. The table counts unique new indices, so do
not add the first snapshot or sum requests from overlapping histories.
Keep #222 open pending the original continuations. Use the
[producer](queue.tsv) and [replay](review/queue.tsv) with the same
row source and a distinct directory for the next snapshot.
