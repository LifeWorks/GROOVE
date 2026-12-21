# Independent serial exchange across state and population rules

[Commands](../../TESTING.md#mixed-point-exchange) use
`5895e8e032534d3d4277949e8ce52e82e3c778b4`. State changes precede
population edits in the text file. Each record has an absolute ID
derived from input order and a relative ID within its own group.
Source, removal and parent records name the required state separately
from the first species index of the site. The mixed fixture covers both
declaration orders and an explicit state on the new point.

## Evidence

Jobs 317246 and 317247 passed 600 serial workflow and 511 release
functional tests on `e6a8ff7`. Job 317249 ran the [128 fresh inputs](population.tsv)
and [384 split comparisons](exchange.tsv) at steps 1, 4 and 9.
A separate zero-survivor test found that an older checkpoint can omit
the ID cursor after all contributors have been removed. The initial
population provides a lower bound on the historical number of points.
The [#147 correction](https://github.com/LifeWorks/GROOVE/issues/147)
uses this bound for independent removals and preserves the original
slot IDs. The test includes an impossible count and a second native
reload. Job 317252 repeated the full exchange with strict assertions.
Its tables match the first run. PBS 317257 checked the raw evidence
against the archive at `6f7b40d`.

| Direction | Result across 384 splits |
| --- | --- |
| Rust reads its own serial export | Exact final native state for all 384, including the RNG stream and observation history |
| Rust reads the #105 and #106 diagnostic build | 384 exact label and copy-number histories and random streams |
| Diagnostic C++ reads Rust and its own files | 384 exact pairs of count tables, labels, trajectories, final XYZ files and random streams |
| Rust reads unmodified C++ | 268 matched the diagnostic outcomes. 40 inconsistent P creation files were rejected under #105. Removal of U and P led to 28 and 48 different count histories under #106. |

The diagnostic build and unmodified executable are the same ones used
in [9dg](../9dg/README.md). For these particular inputs the diagnostic
C++ final XYZ files also matched uninterrupted execution. See the
[serial placement warning](../../README.md#exporting-sources-and-sinks)
before applying that result to another build.

## What survives an import

Of the 384 terminal states after import from the diagnostic build,
84 were byte-identical, 148 differed only in centers, 24 only in IDs,
48 in centers and IDs, 4 in IDs and global sampling order, and 76 in
all three. The largest coordinate difference was 7.11 × 10⁻¹⁵.
Filtering the order by the removable type always gave the same slot
sequence. Original serial files lack RX1 identities and the RO1 global
order. Continue from the native archive when these fields matter.
