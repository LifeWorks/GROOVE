# Repartitioning bodies with independent removals

[339356](339356.log.txt) ran the [24 cases](protocol.md) on solver
`2bdeb9e` and driver `1810fe2`. The [432 intervals](combined.tsv) and
[960 checkpoint rows](combined_components.tsv) preserve four successive
rate changes. The driver reconstructed each loss from the old state,
bond membership and draw for the member's ID. It checked the cumulative
observation labels against the retired sets of each type. For the shared
label only the first declaration supplies its initial value.

[339643](capture/339643.log.txt) read the two tables back from Git and
matched them to the producing job. It archived [72 cuts](cuts.zip)
from steps 7 and 9. [339674](review/339674.log.txt) used `ced6f47` to
regenerate the [summary](summary.tsv) without the producer's files and
to resume on one rank, two ranks with two workers each and four ranks.
All 216 continuations passed 504 component and 1,512 output comparisons.
Disabling removal preserves the members present at step 7. For instance,
B_empty_box has two survivors when reopened and one if rapid removal
continues.

See the [producer](queue.tsv), [capture](capture/queue.tsv),
[replay](review/queue.tsv) and [replay instructions](../../TESTING.md#distinct-removal-rates-and-observation-labels).
Use `cmp rust/reports/9ka/summary.tsv rust/reports/9ka/review/summary.tsv`
to compare the tracked summaries.
