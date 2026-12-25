# One editable type among three soluble rigid partners

The [protocol](protocol.md) varies the template index, site count, creation,
removal and activation in a box and a sphere. In 336278 the solver and
`nerdss-data` at `22c9681` passed [144 segments](mixture.tsv) across
24 cases and [744 component records](mixed_components.tsv). Both
unchanged partners keep their original IDs. After the selected type
disappears the other two can still bind, dissociate and migrate.

| One-rank histories | Created | Removed | Bound | Released |
|---|---:|---:|---:|---:|
| Box | 207 | 75 | 41 | 41 |
| Sphere | 207 | 75 | 45 | 44 |

Each count sums 12 histories once. See the [case totals](summary.tsv).
[336303](review/336303.log.txt) restored all 24 step-7 three-rank
[archives](cuts.zip) from Git. Continued runs on one and four ranks
matched all 144 component and 336 output digests.

## Development record

* [336185](336185.log.txt) rejected both new tests. At `c7f5f46`
  a peak-count check missed simultaneous creation and loss (#291).
  The new global count also doubled the exchanged bytes (#292).
  `e781d1e` checks issued IDs and validates fixed partners on their
  own ranks. The common count stays at eight bytes.
* 336219, 336220, 336223, 336225 and 336227 passed 15 rigid, 12
  spatial, 783 serial, 674 functional and 50 space tests. 336242,
  336244 and 336246 preserved the seven original tables for
  [turnover](../9iw/README.md), [rate edits](../9ix/README.md) and
  [catalytic release](../9jd/README.md).
* 336240 exposed an [invalid site declaration](336240-A.mol.txt)
  in the driver (#293). After fixing it, 336252 reached the [mixed
  trajectory](336252-particles.tsv) and the [event table](336252-events.tsv)
  exposed a single-width assumption in the merger (#294).
  `22c9681` records the editable type for mixed runs and preserves
  each fixed ID and width through gaps. 336280 passed 784 serial
  tests. 336283 preserved both single-template tables.

See [receipts](receipts.tsv), [archive replay](review/receipts.tsv),
[serial comparisons](../9jj/README.md) and
[reproduction](../../TESTING.md#mixed-soluble-turnover).
