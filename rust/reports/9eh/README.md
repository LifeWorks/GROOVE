# Conditional rates sharing a rigid product

A four- or seven-site template can select an association rate by the
state of a spectator and by the free sites at either end. Each row
retains its rate and condition order on serial exchange. All rows of
one product share a single population for release. The serial algorithm
in `check_for_unimolecular_reactions_population.cpp` uses its first
intrinsic reverse rate whenever the others differ by at most 1% relative
to it. A zero first rate requires all reverse rates to be zero.

[317474](before.tsv) at 15abdbc gave 64 matches, 16 early Rust errors
and eight expected rejections. The discrepancy under
[#170](https://github.com/LifeWorks/GROOVE/issues/170) affects both
1,990,000 and 2,020,000 after a first rate of 2,000,000.
[317475](wide_rates.tsv) at b877be8 passed all 80 accepted rows and
240 continuations at step 1 against 316507. They include full and
rate-only second declarations, reversed endpoints, reordered spectators,
disabled channels, a free switch, held bonds and repeated release.
There were 190 joins and 172 releases. Both values are present on each
of the 32 serial records from the two near-rate cases. For the eight
rows at 2,020,001 Rust rejects the model during loading. C++ rejects
six on encountering a bond and completes two without a bond.

317478 reproduced the 108 [wide state cases](../9ed/README.md).
317476 and 317477 exposed old expectations for 1.00022 vs 1.00023
and 0.03 vs 0.03001. After 98e3ebc, 317483–484 at 895fc27 still had
the latter expectation. The tests now require both near cases to
load and reject 1.01023 and 0.031 respectively. The surface comparison
uses converted intrinsic values. 317485 and 317486 at 594013f passed
639 serial and 550 overlapping functional checks. 317493 at cf5e3a9
verified the raw files. See [replay commands](../../TESTING.md#conditional-rigid-product-rates).
