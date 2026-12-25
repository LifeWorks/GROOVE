# Introducing sources and sinks after a distributed restart

[341358](341358.log.txt) ran the [protocol](protocol.md) on solver
`3822f901672272ba80b310f2129b07de9c40e0df` and driver `2269d20e`.
For two geometries, two parent bond states and six rule sets it checked
72 [fixed and rate-only segments](parents.tsv) and 432 [variable
segments](combined.tsv). A and B retain their pose, site states and
bond through the immediate rate change and addition of C. After placement
the new source and loss counters start at the template copy counts.

All [960 checkpoint records](combined_components.tsv)
agree with the expected physical events and earlier equivalent branch
where applicable. Each case uses a direct and staged continuation.
The step 7 cuts together retain 61 encounter records before the rate
stop. The stop removes all of them. All four three-source cases reach
zero population on one branch and grow on the branch reactivated
from step 7. The [summary](summary.tsv) records the two final counts
side by side.

[341626](review/341626.log.txt) captured six cuts per case, including
the fixed NRAM1 parent, NRAM3 rate change, immediate NRAM4 addition
and three later NRAM4 cuts. [341659](review/341659.log.txt) reloaded
the [archive](cuts.zip) from Git at `e9fa9051`. Early cuts ran both
an immediate save and a direct continuation on three grids. Late
cuts ran to the final step on all three grids. All 648 continuations,
1,584 component digests and 4,536 output digests agree. The
[replayed summary](review/summary.tsv) is identical. See
[TESTING.md](../../TESTING.md#introducing-turnover-on-a-rigid-addition)
for the producer and replay commands.
