# Release trajectories also request the earlier grid

[343486](343486.log.txt) saved [241 new direct integrations](rows.zip)
from 336508. Its first review exited 1 because the caller also
requested k = 2,500,000 from the previously computed grid. The
original reader assumed all calls used k = 250,000.
[#317](https://github.com/LifeWorks/GROOVE/issues/317) is corrected
at `308532c9`. Validate each pair at the recorded rate. Only indices
missing from the original 708 entries can use the single-rate cache.

[343536](review/343536.log.txt) recomputed [both](review/history.tsv)
[tables](review/integrals.tsv) from the identical ZIP with
`ROW_ARCHIVE=fifth,RAW_SNAPSHOT=1`. All 241 rows pass, including
the preceding 217 unchanged. The maximum absolute errors are below
5.367276 × 10⁻⁶ and 5.367278 × 10⁻⁶ for Rust and the refined grid.
[343544](review/343544.log.txt) reproduced the earlier tables from
`ROW_ARCHIVE=fourth`. Preserve the original [#222](https://github.com/LifeWorks/GROOVE/issues/222)
returns separately. Some call streams are still incomplete.
