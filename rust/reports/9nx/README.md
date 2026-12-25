# Adding residents and reversible passages

The solver at `06c6a677` extends an existing spherical compartment at
a restart. [348070](348070.log.txt) ran the 12 transit cases and three
unit tests. [348071](ci/348071.log.txt) ran the 872 serial tests and
[348072](ci/348072.log.txt) ran the 760 functional tests. These suites
overlap. All passed. The two new transit cases use the
[partners](../../tests/fixtures/compartment/partners) declarations.

* Preserve the side of each existing template. A new passage requires
  both new templates in one file, with matching geometry and mobility.
  One destination can start with zero copies.
* Append IDs after the last existing ID. A new same-side association
  can pair an original particle with an added resident. Keep the
  original contact history and the earlier passage ordering.
* Use the existing native and serial writers. Apply each edit once,
  even on successive zero-duration cuts.

[9ny](../9ny/README.md) and [9ob](../9ob/README.md) check both
directions through the serial reader. [9nz](../9nz/README.md) and
[9oc](../9oc/README.md) check distributed ownership. All four use
the same solver, built before the new validation drivers. The
eighth common regression uses an earlier solver.
