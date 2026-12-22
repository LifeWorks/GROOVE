# Two observed switches after crossing a compartment wall

Two destination switches turn on in site order, one step apart.
The incoming particle starts with both destination sites in their
initial states. With a crossing at step t, the first change contributes
one at t + 1 and the second at t + 2. Particles staying on the original
side contribute zero to both counters even if initially activated.

| Scheme | Columns | Forward declaration and cut | Reverse declaration and cut |
|---|---|---|---|
| distinct | leg, one, two | 318207 at 2 | 318213 at 4 |
| shared | leg, total | 318214 at 1 | 318208 at 3 |
| overlap | leg | 318209 at 1 | 318215 at 3 |

Each job at `f3d8a7118b8f4bdcbf6131eb89fa2fe44da64f35` uses the
[diagnostic reference for #167](../9ef/README.md) from a copy of
316507. A single particle cannot form a bond here, so the shared
bond label isolates the two switches. Each job had eight entries,
two exits and 22 trajectories with no transfer. With ordinary 316507,
318210 completed the same 22 non-crossing cases. All ten crossing
cases stopped with the existing invalid-state error in the reference.
The ordinary result in [counts.tsv](counts.tsv) refers to that single
comparison of 32 physical inputs.

318230 reconstructed values from the crossing step. 318231 replayed
the full test. Of 192 cuts, 156 had no changes, 14 had the first
change only, and 22 had both. The archive checks the counters in
the underlying v17 layout wrapped by v44, both text writers and all
576 native and serial continuations. 318211 and 318212 ran 715 and
617 checks with overlap at `d4312a2eb346f1fa0e62530dd1acbd0d2aa60c57`.
See [reproduction](../../TESTING.md#observed-compartment-switches).
