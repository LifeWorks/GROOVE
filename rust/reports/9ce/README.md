# Natural fallback and same-revision regression

316600 placed 12, 16 or 30 mobile PIP2 molecules around the projection of
a slowly diffusing AP2 site. Four radii span 1.0–1.3 nm. The initial poses
use the seed 123 orientations from the [9bx controls](../9bx/README.md).
The contact search, time step and retry limits are unchanged. Only the PBS
copy prints the substep and redraw counters.

Six first frames differed in the initial run. In the C++ box fallback each
moving body checks if its **partner** lies on the membrane. The AP2 visit
uses a planar distance to PIP2. In the reverse visit the PIP2 checks the
three-dimensional distance to AP2. The ordinary cluster pass still uses
the planar distance only when both bodies are attached. `fd79ecf` applies
the directed rule to explicit serial comparisons for
[#100](https://github.com/LifeWorks/GROOVE/issues/100). 316603 and 316606
agree on all twelve traces, random states and native splits, with ten
fallback calls across nine trajectories. The new integration fixture
records the starting coordinates and first C++ frame for 12 sites at
1.05 nm.

## Cross-module results

All [19 jobs](regression.tsv) use `b8c56f16516ad1042ed42133063089e209c92ae9`.
316610 passed 457 functional, documentation and focused unit tests. The
other 18 jobs match 21 archived tables. The suite retains the reported
rounding in 9bv and 9cc and the three #87 wall differences in 9bq.
The separate rapid-release #80 comparison was not rerun here.
The sphere additions and spherical competition cases use the earlier
311745 sphere reference. This stage predates point observable support.

Use `python3 -B rust/reports/9ce/check.py target/pbs` with the original
PBS results or omit the last argument for the portable archive check.
