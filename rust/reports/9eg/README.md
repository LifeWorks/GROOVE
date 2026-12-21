# Two additions of stateful rigid bodies

Solver de230e6 decodes the original parent before adding each batch.
The site permutations of new molecules use the width of each template.
The first addition introduces D with four sites, the second E with seven.
Both bind A only after x reaches P while y remains P. D switches on the
next step and E changes stochastically. The parent holds a bond, cycles
through multiple partners or changes the state of A. In the cycling
case C already has a third site when the first checkpoint is written.

| Container | PBS | cases | traces binding D | traces binding E | E switches across the two schedules |
|---|---|---:|---:|---:|---:|
| [Box](wide_add.tsv) | 317463 | 24 | 0 | 1 | 280 |
| [Sphere](wide_sphere_add.tsv) | 317464 | 24 | 2 | 3 | 281 |

Each set at 032c319 uses four seeds, three modes and one or twelve
copies per new type. Both additions can follow step 1 together or the
second can follow step 3. Each schedule is compared to its own controls.
Across 48 cases, 96 native splits at steps 4 and 6 recover the final
native state exactly. The 144 serial continuations comprise 48 imports
of the original C++ parent, 48 imports of a Rust export after adding D
and 48 C++ runs after a Rust export with both additions. 317473 at
11fe22f checks the original counts, printed poses, transition matrices
including lifetimes, final coordinates and random stream. The C++ return
writes counts on the restart frame and begins motion output one step
later. Its last samples repeat. The Rust unit test allows less than
1e-12 nm for roundoff converting absolute site positions back to offsets.
All other native fields, including states and clocks, must agree exactly.

317454–455 passed 637 serial and 548 functional tests. 317456–457
reproduce the existing two-site tables. The updated driver f7082f1 in
317460–461 reproduces both again. 317458–459 stopped at the first cycling
case because the fixture added C(w) after the bond block. C++ omitted
the site and wrote nine units while Rust included it and wrote ten.
[#169](https://github.com/LifeWorks/GROOVE/issues/169) adds a diagnostic
and a test for coordinates following a field. The fixture now places w
in the COM block. 317465 and 317467 passed 638 and 549 checks, respectively.
The functional suite overlaps the serial one. See the [PBS commands](../../TESTING.md#mixed-width-assembly-additions).
