# Third comparison of requested high-rate indices

[341657](341657.log.txt) saved 172 distinct completed indices from
336508 at k = 250,000. They include all 111 from the
[second snapshot](../second/integrals.tsv) unchanged. The
[comparisons](integrals.tsv) meet the 1.1 × 10⁻⁵ tolerance for both
the Rust and independently refined values. Maximum absolute errors
are below 5.367276 × 10⁻⁶ and 5.367278 × 10⁻⁶ respectively.

[341677](review/341677.log.txt) reproduced both tables from the
[archive](rows.zip) at `cd91fc87`. The [request records](history.tsv)
still refer to four in-progress trajectories. Keep [#222](https://github.com/LifeWorks/GROOVE/issues/222)
open. Replaying this sample requires `ROW_ARCHIVE=third` and
the [review revision](review/queue.tsv). Collect the next snapshot
under a new name.
