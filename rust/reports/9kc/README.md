# Paired and triple sources in the serial solver

All 144 [box](box.tsv) and [sphere](sphere.tsv) starts on `23a6354`
passed native recovery and Rust reimport of RX1 at both cuts. These
are 288 distinct continuations per format. Driver `49592ef`
reconstructed template assignments even across retirements. It also
reproduced both [box](check/box.tsv) and [sphere](check/sphere.tsv)
controls from [9jz](../9jz/README.md).

* In the box, creation alone matches the reference for all 24 starts
  in both source orders combined. Across all 72 starts, 26 agree.
  Rust matches all 58 usable C++ imports. The other 86 require RX1.
  Returning from Rust to C++ matches 64/144 cuts with either previous
  executable. The [tracked order](../9jx/README.md) preserves every
  old match, reaching [96/144](tracked.tsv) for standard and
  [144/144](tracked_diagnostic.tsv) for diagnostic. Retain #105, #106
  and #164 for their distinct reference effects.
* In the sphere, the 24 creation-only starts include 23 exact matches.
  All 48 C++ imports match and 46 Rust returns match. The remaining
  two returns and one fresh run differ in one printed coordinate of
  A, with B then C as sources and seed 1. Preserve
  [#308](https://github.com/LifeWorks/GROOVE/issues/308). The 48
  spherical removal cases use only the Rust comparisons under #232.

See the [summary](summary.tsv), [submissions](queue.tsv),
[earlier controls](check/queue.tsv) and [protocol](protocol.md).
Recount via
`python3 -B rust/reports/9kc/check.py | diff -u rust/reports/9kc/summary.tsv -`.
