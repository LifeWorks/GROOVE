# Interleaved state changes and bonds

[#220](https://github.com/LifeWorks/GROOVE/issues/220) affected C++ imports
when a free switch preceded one or more reversible products. The Rust
writer placed every switch last. This changed the forward IDs on
templates and the reverse references. The two transfer IDs already
matched after [#217](../9fr/README.md).

In de0aadb the forward array follows the input, the reverse array
contains just reversible products and the absolute ID includes all
preceding reverse and transmission records. Free changes still run in
site order, with at most one successful free switch per particle per
step. A rate change keeps its position in the combined declaration list.

## Compartment fixtures

| Layout | First run | Corrected | Switches in template order |
| --- | --- | --- | --- |
| Before transfer and bonds | 318131 | 318139 | 0 |
| Between transfer and bonds | 318132 | 318140 | 0 |
| Between bonds | 318133 | 318141 | 2 |
| Two switches | 318136 | 318142 | 2, 7 |
| Two switches declared in reverse | 318137 | 318143 | 7, 2 |

Before correction all 160 imports failed. After correction 160/160
matched, with 50 transfers and 480 continuations. As in [9ef](../9ef/README.md)
the reference includes the #167 diagnostic to retain default destination
labels. 318134 stopped after two rows because the first checker expected
both free switches on the first step after transfer. The two programs
agreed on consecutive steps. 318136 and 318137 use the corrected test.

[positions.tsv](positions.tsv) records the first transmission ID,
forward absolute IDs, reverse absolute IDs paired with their forward
indices, and template switch indices. 318170 reconstructed this table
from both writers. 318172 started while the release suite was still
compiling. 318173 repeated the audit after all controls finished.

## Release coupling and regression

The [9bt controls](../9bt/state_release.tsv) use reference 316507
including the committed #88 correction. 318157 and 318159 put the
switch before the bond and split at steps 1 and 3. 318162 and 318165
reverse that order. All four tables match the original 24 cases with
both free and catalytic switches, for 96 trajectories and 288
continuations. The archive check reads both coupling IDs in the
forward and reverse records from C++ and Rust.

Serial 318144 passed 712 checks and release 318145 passed 614 with overlap.
318146 reproduced [240 transfers](../9fs/fixed.tsv), 318148 and 318152
reproduced the [100 and 96 rate cases](../9ej/README.md), and 318150
reproduced the [48 add sequences](../9ek/sequence.tsv). See
[reproduction](../../TESTING.md#interleaved-assembly-switches).
