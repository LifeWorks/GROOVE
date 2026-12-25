# Two serial placement policies

Solver `c902d01f334ec37dcf60ec897df972e4c1d0de45` keeps the
historical `--serial-add` option and its identities. It adds
`--serial-add-current` to use the full interval when drawing x
in a box. Both policies reuse the placement draws and propagate
the virtual carrier after the addition. In a sphere the two options
produce the same poses. The default mode advances the stream.

[347403–347405](receipts.tsv) passed 39 focused, 846 serial and 735
release checks, with overlap. [347406 and 347407](reference/receipts.tsv)
saved 381 [box](reference/box.zip) and 426 [sphere](reference/sphere.zip)
files. Their initial comparison used the original B-current folder
as a Rust output under [#353](https://github.com/LifeWorks/GROOVE/issues/353).
Keep the [box](reference/box_error.log.txt) and [sphere](reference/sphere_error.log.txt)
diagnostics. Driver `17892d8d784b555576dc5d8fd53d0716acc99080`
uses separate folders for Rust and reads both archives from Git.

[347408 and 347409](replay/receipts.tsv) verified the [protocol](protocol.md)
and the original [9md comparisons](../9md/README.md). All 96 native
step-six cuts matched their controls. For every completed C++ run all
population values, printed coordinate records and active MT words agreed
with the corresponding placement policy over steps four through ten.

| Geometry | Current | Historical | Missing |
|---|---:|---:|---:|
| [Box](replay/box.tsv) | 14/14 | 15/15 | 19 |
| [Sphere](replay/sphere.tsv) | 17/17 | 17/17 | 14 |

These totals include the 48 single-type runs. All 33 unavailable
original three-type results remain open under #352. Each completed
trajectory retains the original XYZ row-count discrepancy under #350.
See the [replay commands](../../TESTING.md#implicit-surface-batches).
