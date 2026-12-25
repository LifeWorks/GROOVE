# Original state-change lists for a site with two catalysts

The [two rate schedules](protocol.md) at `d77cebfe` use driver
`cf8306c7` and C++ reference job 316507. Both [producer jobs](receipts.tsv)
exit zero after collecting the verdicts. The [slow](slow.tsv) and
[stop](stop.tsv) tables each have 60 cases. They reproduce 480 native
and 480 Rust serial continuations in total. C++ accepted the exported
files on all 240 returns. **All 120 original imports failed.**

[The first import](first_import.log.txt) expected a single forward
index, 10. The [original](../../tests/fixtures/state_plane/catalysts-1.txt)
from 347121, syn-distinct-switch-123, records 10 and 12 on that plane
site. Each catalyst still lists its own index. Both Rust endpoints had
used the first match. See [#341](https://github.com/LifeWorks/GROOVE/issues/341).
Keep these verdicts with the earlier solver when rechecking the
ordered lists.
