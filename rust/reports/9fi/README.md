# 9fi · Spatial output on parallel lines

The [output driver](../../pbs/domain_output.py) on
`7f000ec26ecd8d3cd5054905ad25593625166da2` placed four pairs at
x = −1 and 1 nm on the four tracks defined by y = ±0.125 nm and
z = ±1.25 nm. In the axial case both partners stay on their line and
`--independent-fibers` applies at launch and resume. In the mixed case
only R stays on the line. Soluble A can encounter any free R.
This revision precedes #209. Include both modes again in the common
revision run.

| PBS job | Configuration | Paired runs | Dense frames | Sparse frames | Bonds | Releases | Changes between samples |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 317917 | [Axial](axial-sparse.tsv) | 32 | 776 | 152 | 554 | 536 | 946 |
| 317918 | [Mixed](axial_bulk-sparse.tsv) | 32 | 776 | 152 | 246 | 242 | 416 |

The 64 dense/sparse pairs cover 508 manifests, 880 complex snapshots,
464 recorded dimers, 436 tables and 928 CIF files. All 1,578 changes
were reconstructed from both schedules. The comparison includes
labeled and unlabeled versions, output disabled for selected files,
a zero-step restart and 20 table joins. Repeated layouts and restarts
are counted as separate software tests.

317925 on `3dfab6ea22eec3bf5b9783f8d60ee079cef82a0e` rechecked the
[ten tables](tables.sha256) and original files alongside all 304
[earlier pairs](../9fe/README.md). See [reproduction commands](../../TESTING.md#distributed-axial-output).
