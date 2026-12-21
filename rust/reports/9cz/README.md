# 9cz · Importing legacy XYZ output

The [reader](../../DOWNSTREAM.md#legacy-xyz) at
`96e9f283921364b99e9f644c4287fa4331c89db0` passed 493 functional tests
(317150). PBS 317151 used driver `31e5e6ba265d9e673b87e700d06fd677a52f5d9a`.
Both ran on capybara. Each [row](xyz.tsv) identifies an input, the exit
status, three independent checks and the normalized file's SHA-256 digest.

| Source | Files | Retained frames | Coordinates | Length corrections | Repeated last frames removed |
| --- | ---: | ---: | ---: | ---: | ---: |
| GUI 317144 | 34 | 374 | 9,296 | 4 | 17 |
| Contact 317103 | 288 | 3,168 | 12,672 | 0 | 144 |
| Independent continuations 317146 | 34 | 170 | 18,926 | 69 | 30 |
| Rigid and implicit examples | 2 | 22 | 187 | 0 | 0 |
| Total | 358 | 3,734 | 41,081 | 73 | 191 |

The [independent reader](../../pbs/legacy_xyz.py) separates raw frames by
iteration markers without consulting the model or copy-number table.
Its normalized bytes agreed for every file. The existing strict reader
then produced the expected CSV row count and the final PDB had one atom
per coordinate. The 15 GUI cases without removals and all 144 contact
pairs also agreed between producers. The [9cx reference conditions](../9cx/README.md)
apply to the contact pairs.

The two GUI removal cases have stale lengths at steps 5 and 8. The
reader preserves input order, including the different C++ survivor order
at step 8. Growth, reuse and empty continuations account for 45, 21 and
3 additional corrections. This addresses the documented formats of #7
and #8 when the matching observations are present. It makes no inference
about particle identity, missing samples or unknown headers. The original
files remain unchanged. See [reproduction](../../TESTING.md#legacy-xyz-matrix).
