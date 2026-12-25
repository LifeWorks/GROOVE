# Independent source decisions in soluble rigid partitions

[340303](340303.log.txt) used solver `23a6354` and driver `7e132ba`.
The 36 [ordered source cases](protocol.md) cover 648 [segments](combined.tsv)
and 1,440 [checkpoint comparisons](combined_components.tsv). The
independent sampler reconstructs every source's count and the
template of every issued ID. The per-rank event rows and all sparse
merged trajectories agree. For instance the stopped A_triple_box
population can empty, and the reopened path can grow again.

[340693](capture/340693.log.txt) checked each input against the Git
tables and saved [108 cuts](cuts.zip). [340703](review/340703.log.txt)
used driver `546d997` to read only the archived cuts and rebuild
the [same summary](summary.tsv). All 324 continuations across one,
two and four ranks agreed in 756 component and 2,268 physical output
comparisons. These include immediate switches of the rate files and
the late resumption from a different rank grid.

Use [the original commands](queue.tsv), [capture](capture/queue.tsv)
and [independent replay](review/queue.tsv) with an available four-core
queue. Check `cmp rust/reports/9kd/summary.tsv rust/reports/9kd/review/summary.tsv`
for the two archived summaries.
