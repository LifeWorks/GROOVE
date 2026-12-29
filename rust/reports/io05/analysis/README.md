# Analysis contracts A08–A11 and V01

[Receipts](receipts.tsv) · [Native tests](../typed/378350.log.txt) · [Wheel build](../extension/378351.log.txt) · [Comparison program](../../../python/tests/pyanalysis.py) · [Rendered panels](panels.png)

[378349](../readers/README.md) passed the original collection and five
new discovery and replica tests. [378350](../typed/receipts.tsv) at
`34c8ebc8` passed 62 data tests and three command tests with the shared
library. This includes a [nonzero synthetic lifetime case with two
types](../../../tests/data/history.rs), different widths, a missing
lifetime section and empty histogram frames. A missing type has zero
counts. An absent matching size within a sampled series has no defined
mass-weighted mean. Empty frames and additive repeated entries remain
visible in GROOVE, even when third-party importers omit them.

[378351](../extension/receipts.tsv) built the extension from `93a10261`
and verified an installation with no packages beyond the wheel and the
standard virtual environment. The lockfile generated there is committed.
[378352](378352.log.txt) built `33e39c6b` offline, passed the bare reader
check, installed the scientific packages and passed the two histogram checks.
The new assertion for the number of multi-type *transition* records
incorrectly assumed the histogram frequency. See
[#656](https://github.com/LifeWorks/GROOVE/issues/656).

[378354](378354.log.txt) ran `2199411d` using the same installation after
checking the core and binding sources for equality. Each of the six
[compressed PBS 377792 inputs](../../../tests/fixtures/io05) decompresses
to the exact bytes in the [original manifest](../../ionerdss/377792.files.sha256).
The [two-type input](../../../tests/fixtures/gui/bind.inp) writes histograms
at all 11 steps and transitions every five, at 0, 0.5 and 1 microsecond.
The test checks both time grids, the raw time headers and all cells of
both 16 × 16 blocks at every transition write. This preserves the type
separation established in [#652](https://github.com/LifeWorks/GROOVE/issues/652).
The [single-type input](../../../tests/fixtures/sites/replay/model.inp)
has five frames. All its matrices, cumulative window differences, lifetimes
and copy numbers match exactly. Sparse shapes, first-seen compositions and
filtered series match on both inputs. Array and table tests keep named
columns, data types and undefined entries. The numerical criterion for
derived floating quantities is the existing relative `1e-14` with zero
absolute allowance. No reference or tolerance changed.

The [installed wheel test](../../../python/tests/pyanalysis.py) additionally
checks missing data, relative identifiers, error categories, cached reads
after files move, refresh, temperature invalidation, unrecognized selectors,
zero matrices, integer and JSON estimates, style settings, supplied axes,
plotted values, saved PNG contents and four legacy routes. Expected
upstream log messages describe absent compositions and undersampled windows.

For a clean replay use `STAGE=pyanalysis` with [the PBS driver](../../../pbs/io05.pbs)
and the [isolated dependencies](../environment/README.md). The optional
`REUSE_PYTHON_JOB` must refer to an identical installed source tree. Without
that setting the driver builds a fresh wheel and installs it before testing.
Production candidate installation is a separate acceptance step.
