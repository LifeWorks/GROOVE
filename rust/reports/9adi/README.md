# Spherical transport and an unmodified soluble trimer

[376215](376215.log.txt) ran the pinned [upstream sphere without implicit lipids](https://github.com/JohnsonBiophysicsLab/NERDSS/tree/64827a11f86a2fa13a4e40499dbbb7d33f4d6f41/benchmarks/nerdss_optimized/regression/sphere_no_implicit_lipid), seed 20260810. The 8,000-step input has three types, each with 100 molecules and two sites. Both solvers completed through step 7999. The initial and final files each contained 900 centers and sites. Every point was within the stated 73.46 nm radius.

| Solver | Initial maximum radius (nm) | Final maximum (nm) | Final median (nm) | Bonds at each scheduled frame |
|---|---:|---:|---:|---|
| Pinned 1.4 | 73.393397 | 73.442569 | 56.824239 | 0, 4, 9, 13, 18, 21, 18, 22, 20 |
| Rust 5ee9dc92 | 73.393397 | 73.406198 | 56.427288 | 0, 11, 21, 23, 27, 26, 32, 30, 33 |

At every frame each free site plus its bound population equaled 100. The three product columns agreed exactly with each solver's bound-pair columns. Time and column layouts matched across solvers. The endpoint values fall within the 20–36 range in the upstream five-run example. That range is descriptive only. This control establishes containment, activity and accounting. One run per solver cannot establish rate equivalence. See [the separate equilibrium test](../9acx/README.md) and [the two samplers](../9adf/README.md).

## Implementation review

* `src/sphere.rs` translates with a local orthogonal frame and a sine/cosine step. It selects a fixed tangent at the poles and returns the input for a zero step. Surface transport rotates the group. Soluble wall reflection works directly from the boundary radius and particle offsets.
* `src/assembly.rs::find_candidates` includes the loop cutoff in the search. `src/spatial.rs::assembly_region` indexes the actual site coordinates in Cartesian cells. Rust needs no conversion from a chord to an angular cell width. A chord is no longer than its arc on a common shell. `src/assembly/cluster.rs` uses the chord for physical overlap on a sphere. Rechecking a pending bond after two groups merge is tracked separately in [#626](https://github.com/LifeWorks/GROOVE/issues/626).
* Eight focused unit and three assembly tests covered pole motion, a tilted release, repeated reflections, binding, spherical retry, continuation and containment. The original case above contains no surface carrier. The two-leg test in [9adf](../9adf/README.md) covers an occupied spherical surface. Recheck this trimer at candidate freeze after the change to loop admission.

## Recheck

Choose a currently available queue according to [the PBS policy](../../pbs/README.md). Use the [pinned reference builds](../9acl/README.md) or rebuild them if the cluster has retired those work directories. Use the new job IDs in place of the original three when applicable. Run from a clean checkout of the tested revision with the referenced upstream objects present.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=5ee9dc92979f1c8e0af94f6b16cf01f3871726a6,CASE=spherical,SERIAL=376070,LEGACY=376072,MPI=376071 rust/pbs/upstream_cases.pbs
(cd rust/reports/9adi && sha256sum -c logs.sha256)
```

See the [submissions](queue.tsv), [queue samples](scheduling/decisions.tsv), [PBS accounting](receipts.tsv) and [successful transcript](376215.log.txt). Logs omit trailing whitespace. The [case driver](../../tools/upstream_cases/spherical.py) writes individual commands, outputs and diagnostics under each job directory.
