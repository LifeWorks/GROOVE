# Catalytic release with a source and a state-selective sink on spatial owners

[335876](335876.log.txt) on `42c7d46` with driver `dab2aa1`
compared two release endpoints, three widths, two containers and
three kinetic schedules. The [protocol](protocol.md) uses distinct
labels for two and four sites, one shared label for seven sites.
Every one of the 36 starts formed a c–q bond at step 1.

| Schedule | Starts | Births | Removals | Joins | Releases | Changes on release | Free changes |
|---|---:|---:|---:|---:|---:|---:|---:|
| Ordinary | 12 | 276 | 0 | 134 | 110 | 0 | 0 |
| Catalytic | 12 | 276 | 34 | 74 | 54 | 54 | 0 |
| Mixed | 12 | 276 | 105 | 50 | 48 | 12 | 165 |

These counts use only the one-rank histories. The [event table](catalytic_decisions.tsv)
retains IDs at all 396 frames. The test independently computes the
eligible population and the source and sink draws. Newborns remain U
at birth. The sink acts only on previously free P bodies. Each pure
catalytic change occurred on the c or q endpoint selected by the input.
[All 216 intervals](catalytic_population.tsv) reproduce the same
physical outputs on the common frames. [1,116 component records](catalytic_components.tsv)
include immediate saves on a different grid.

[335880](335880.log.txt) used `106dc6d` and the [36 stored cuts](cuts.zip)
without the original producer. It reproduced 324 later component records
and 504 physical output digests over 72 continuations. 335877 and 335878
reproduced both original tables in each of [9iw](../9iw/README.md) and
[9ix](../9ix/README.md). See [the six groups](summary.tsv),
[receipts](receipts.tsv) and [commands](../../TESTING.md#catalytic-turnover-on-spatial-owners).
This stage compares the spatial implementations. The original serial
exchange results remain in [9iy](../9iy/README.md) and [9iz](../9iz/README.md).
