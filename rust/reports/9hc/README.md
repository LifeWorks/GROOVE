# Reordered creation declarations for two rigid types

At `2b0b5d5ef733eccdeaffb47f8db7a4fe40658383` the parser resolves a
whole-body source using the declared product type. It keeps its original
position in the sampling order. A restored particle is checked against
the enabled rate of its own type. A second source for the same type
is rejected. The two-template path still requires an inactive implicit
plane, a box and exactly one creation rule per soluble type.

[288 histories](counts.tsv) include eight cases with four seeds in each
cell. Each run compares the serial copy counts, coordinates, generator
state and observations, then checks a native split, a C++ import and a
return to C++. All seven comparisons passed for every history.

| Placement of the two sources | Distinct labels, step 3 | Shared label, step 1 | Plain, step 5 |
|---|---:|---:|---:|
| Reversed before the reversible reactions | 318521 | 318524 | 318528 |
| One on either side | 318522 | 318526 | 318529 |
| Both after the reversible reactions | 318523 | 318527 | 318530 |

Each cell had 64 initial bodies and 73 creations. The two soluble types
ended with totals 65 and 72 in the forward order and 72 and 65 in reverse.
The four outputs used for the physical digest are the copy numbers, final
coordinates, trajectory and RNG state. Compared with the original
[9fz](../9fz/README.md) order, both placements that keep the source order
produce the same digests. Reversing the draw order changes exactly the
12 single-source and simultaneous-growth histories per label scheme.
Each still agrees with the independently executed reference on its own
input.

318519 and 318520 passed 722 and 624 checks with overlap. 318535 rebuilt
the type counts and labels from the original files. See the
[commands](../../TESTING.md#two-source-declaration-order) and [checker](check.py).
