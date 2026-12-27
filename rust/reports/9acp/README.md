# Numerical controls for the optimized solver

**#587.** Code landed in `70ec0f35`, with compile corrections in
`38bef006` and `f43138fc`. PBS 376108 passed 32 library, three planar
action and five surface tests, plus the two-rank CLI checks, formatting and
Clippy. The [independent high-rate control](376109.log.txt), skipped by
the ordinary library test selection, passed separately on 376109. Its
driver-only revision `957ef8a0` retains the same implementation. Reproduce
that check with the fourth row of [queue.tsv](queue.tsv).
[376106](376106.log.txt) stopped on an inferred integer type in the
radial solver. [376107](376107.log.txt) built both executables but stopped
on the test helper's inferred argument lifetime. Neither is a test pass.

## Field map

The [upstream policy](https://github.com/JohnsonBiophysicsLab/NERDSS/blob/64827a11f86a2fa13a4e40499dbbb7d33f4d6f41/include/numerics/numerical_settings.hpp)
is parsed in `src/classes/class_Parameters.cpp` and compared in
`include/numerics/comparison.hpp`. Rust uses `src/numerics.rs` during
`input.rs` model compilation. Names below omit the common `numerics` prefix.
Upstream reaction files below are in `src/reactions/`.

| Suffixes | Upstream decision | Rust decision |
|---|---|---|
| IntegrationAbsError, IntegrationRelError, IntegrationFallbackError, IntegrationTailCutoff | integrator.cpp, integral precision and truncation | plane.rs, refinement of capture and radial transfer tables, final fallback and outer extent |
| NormalizationAbsError, NormalizationRelError | create_normMatrix.cpp | plane.rs, independently refined Gauss-Legendre integration |
| TableRateAbsTolerance, TableRateRelTolerance, TableDiffusionAbsTolerance, TableDiffusionRelTolerance | determine_2D_bimolecular_reaction_probability.cpp and the implicit lipid variant | reaction.rs and plane.rs, compatible fixed disk selection within the same radius and model |
| ExplicitLipidFlatDiffusion, ImplicitLipidFlatDiffusion | add_3D_rotational_diffusion in bimolecular_reactions.hpp | assembly.rs, implicit.rs and reservoir.rs, contribution of each lever arm to encounter diffusion |
| AssociationSameAngleAbsTolerance, AssociationSameAngleRelTolerance, AssociationRotationTolerance, AssociationEndpointSignTolerance | theta_rotation.cpp, omega_rotation.cpp, phi_rotation.cpp, calculate_omega.cpp | angles.rs, angles/rod.rs and angles/plane_change.rs, retained poles, turn convergence and twist sign |
| Vec3DCoordinatePrecision | class_Vec3D.hpp and determine_shape_molecule.cpp | input.rs, site_rules.rs and reaction.rs, rounded point classification without rewriting coordinates |

## Reproducibility and acceptance

The peer wrote all 17 supplied values exactly in `parameters.numerics`.
Rust rejected invalid settings, including degenerate tolerance pairs and
a renamed key. The custom planar case produced the same final native
snapshot in serial, on two workers and after a step-5 split. A different
precision in the resume input was rejected. Tests independently exercised
cutoff decisions, half steps of coordinate rounding, a real rigid rotation,
table reuse, error fallback and detection of unattainable precision.
The refined contact probability was 0.59239687292457 against
0.59239687293. At D=1.08 and 0.84 the high-rate flux probabilities were
0.1905367824 and 0.1610137853, both inside the existing 5e−6 absolute bound.

Rust retains its finite-volume solver and Laplace inversion. A custom
integration request compares successively refined estimates through 8×
the original grid refinement, with a fourth-order Richardson estimate
on the stored nodes. The tail can extend the original domain. Custom
normalization uses up to four panel halvings. A failed accuracy request
reports an error. The default solver and acceptance thresholds are unchanged.
The controls do not remove spatial interpolation error or promise a
bitwise match to GSL.

Fixed planar tables use declaration order, retain the initial key and
keep the current diffusion scale. Unrelated radii and inactive rates are
kept separate. Dynamic products and implicit contacts retain exact
per-product keys. This avoids order-dependent reuse across dissimilar
geometries, restarts and workers. Per-model settings do not change
other simulations. JSON exchange is tracked separately in #582.

## Recheck

Choose a currently available queue according to [the PBS policy](../../pbs/README.md). Use the [pinned reference builds](../9acl/README.md) or rebuild them if the cluster has retired those work directories. Use the new job IDs in place of the original three when applicable. Run from a clean checkout of the tested revision with the referenced upstream objects present.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=f43138fc324ad128c30130415c7579b4c8d25868,CASE=numerics,SERIAL=376070,LEGACY=376072,MPI=376071 rust/pbs/upstream_cases.pbs
(cd rust/reports/9acp && sha256sum -c logs.sha256)
```

See the [submissions](queue.tsv), [queue samples](scheduling/decisions.tsv), [PBS accounting](receipts.tsv) and [successful transcript](376108.log.txt). Logs omit trailing whitespace. The [case driver](../../tools/upstream_cases/numerics.py) writes individual commands, outputs and diagnostics under each job directory.
