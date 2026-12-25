# Two plane schedules on the same initial poses

[Both schedules](../9lc/protocol.md) used `bd518658` with C++ reference
316507. These are distinct versions of the comparison driver and its
starting coordinates. Keep each failure with the original input.

| Driver | Receipts | Completed cases per schedule | First exception |
|---|---|---|---|
| 19c26c7e | [346848, 346849](receipts.tsv) | 0 | [#331](https://github.com/LifeWorks/GROOVE/issues/331) |
| 47ee8d9f | [346850, 346851](review/receipts.tsv) | 1 | [#332](https://github.com/LifeWorks/GROOVE/issues/332) |
| 98ccaa47 | [346852, 346853](order/receipts.tsv) | 19 | [#333](https://github.com/LifeWorks/GROOVE/issues/333) |
| e64149c7 | [346854, 346855](bridge/receipts.tsv) | 58 | [#334](https://github.com/LifeWorks/GROOVE/issues/334) |

The first return had no observable labels. An absent C++ observable
file is accepted only when the Rust table is empty and there is no
label declaration. The second attempt used seed 123 centers with
seed 17 rotations. The [first seed 17 rod](review/slow.log.txt) could
not start. Aligning with the rotation of each seed let it proceed.
The [next failed parent](order/slow/parent.log.txt) placed an arm below
the wall. Keep the [centers](order/slow/centers.txt) and [untranslated
offsets at separated centers](order/slow/rotation.xyz.txt).

Six seed 17 controls now lift the soluble partners by 5.188 nm and
preserve the distance between their arms. These six per schedule
exercise a different distance to the membrane. The same coordinate
file is used in both languages. No seed 123 poses changed.

The completed [slow](bridge/slow.tsv) and [stop](bridge/stop.tsv)
tables have two import failures each despite zero exit codes. Only
the converted site in the original step-one file failed. Both
C++ returns succeeded for both seeds. [9le](../9le/README.md) verifies
the two import fixes against every column in the other 56 cases and
every completed prefix here.
