# Converted adapter across regional cuts

The original [348050](348050.log.txt) proposed a 0.939081291 nm
head separation before the first step. Keep its [center](input.txt),
[local trial](local.tsv) and [rejection](one.log.txt) under #381.
After calibration [348052](review/348052.log.txt) reached the final
suffix check. The earlier indexing assumed all direct continuations
began at step one. Its [actual series](review/full.csv) starts at
three. Under #382 `8b43686e` uses the measured first step and verifies
the length of every column, including transition samples.

With solver `0805511e`, [348056](check/348056.log.txt) checked
[60 segments](check/domain_anchors.tsv) and [210 frames](check/anchor_events.tsv).
Both declaration orders had free P at one. In the near and boundary
cases the bond formed at two, survived the U edit and disappeared at
four after the P edit. Neither far control bound. The two boundary cases
combined partners from different ranks. The connected complex stayed
on the same side at three. [9nw](../9nw/README.md) moves it across.
All merged comparisons agree. [348057](check/348057.log.txt) reproduced
the 192 stop segments and 1,080 frames of [9nh](../9nh/README.md) with
the earlier origin. [check.py](check.py) verifies both original tables.
