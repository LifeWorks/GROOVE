# Addition and continuation from optimized restarts

[376201](376201.log.txt) passed the unmodified [upstream case list](https://github.com/JohnsonBiophysicsLab/NERDSS/blob/64827a11f86a2fa13a4e40499dbbb7d33f4d6f41/benchmarks/nerdss_optimized/regression/add_file_restart/cases.tsv) on both solvers. Each case used seeds 20260810 and 20260811, 2,000 steps per leg and only the upstream schedule edits. There were two full repeats per solver and geometry. Within each solver, all DATA and RESTARTS file hashes agreed across repeats. The first leg had 101 slots including the carrier and 300 real units. After the addition there were 201 slots, 600 real units, 100 A, 100 B and 8 species columns through step 3999. Both new product columns were absent before the edit. All identifiers and type counts agreed.

| Geometry | Rust A–M, B–M at 3999 | NERDSS A–M, B–M | Starting copies of M |
|---|---|---|---|
| Box | 1, 3 | 2, 0 | 3755 |
| Sphere | 14, 10 | 16, 8 | 24839 |

The differing trajectories already diverge before the addition. [376204](376204.log.txt) used exactly the same upstream JSON at 1999 and the same second seed. Both restored all 100 A centers and arms at printed precision. The minimum A–B distances across the 10,000 new reactive pairs were 12.415594 nm and 21.598400 nm respectively, above sigma 1. Every recorded row in both solvers conserved A, B and M. The initial rows after the edit agreed.

## Why the coordinates diverge

The [default optimized Gaussian](https://github.com/JohnsonBiophysicsLab/NERDSS/blob/64827a11f86a2fa13a4e40499dbbb7d33f4d6f41/src/math/rand_gsl.cpp) uses GSL Ziggurat. Rust uses the polar sampler on the same MT19937 stream. [376209](376209.log.txt) checked the entire first free A displacement vector against each implementation's Gaussian at a shared starting offset after addition. The difference is present even at the first step with no change to the particle properties. For D = 50 and dt = 0.1 the coordinate standard deviation is sqrt(10) nm.

| Case | Common offset | Polar pairs rejected | First accepted polar pair |
|---|---|---|---|
| Box | 601 | 0 | 601 |
| Sphere | 1167 | 3 | 1173 |

Both displacements reproduced from the prescribed seed within 1e-7 nm. [376205](376205.log.txt) initially assumed polar sampling throughout. [376206](376206.log.txt) showed that the legacy binary also uses four uniforms per orientation, versus three for the optimized placement. Those streams therefore cannot serve as one another's matched control. [376208](376208.log.txt) identified the offset of the first *accepted* polar pair. [#624](https://github.com/LifeWorks/GROOVE/issues/624) corrects that diagnostic and checks every preceding rejection. The earlier observations are retained. This test verifies shared placement and the immediate source of divergence. The [existing placement comparisons](../9me/README.md) and [original archive comparisons](../9act/README.md) remain independent. Long trajectories need not match across samplers.

## Source review

- `parse_input_for_add` and `generate_coordinates_for_restart` map to `Model::apply_additions`, `extend_points`, `extend_bodies`, `extend_surface` and `Simulation::extend_surface`. Added particles use successive stable IDs. The typed endpoint graph retains the original links when output species numbers shift. New templates carry their own states, transition widths and sampling groups. Only new placements can be resampled. See also [the earlier continuation cases](../9wm/README.md).
- `read_restart` restores the box and rotational mobility. Rust recomputes complex properties using the restored template values. The [compartment and surface imports](../9act/376140.imports.tsv) and [exchange](../9acu/README.md) cover geometry, transmission, stored contacts and RNG pairing. `archive/bridge.rs` reads the compartment metadata and the saved surface census and table, and `archive/save.rs` emits the protein census and a cold cache. The Rust kernel rebuilds probabilities. No claim is made that a warmed table or a rank-local random stream is byte-identical in both formats.

## Replaying the two follow-ups

After the primary job below, use the current script at `e5faeaea0dd9d213ab8fc5a7372d6c40e9d9992d` for `CASE=add_cross,ADD_SOURCE=<addition job number>` and then `CASE=add_trace,ADD_SOURCE=<addition job number>,ADDED=<add_cross job number>`. Replace CASE and REVISION, keeping the same three reference build IDs. The follow-ups read the original job directories. [Queue arguments](queue.tsv) give the exact archived invocations.

## Recheck

Choose a currently available queue according to [the PBS policy](../../pbs/README.md). Use the [pinned reference builds](../9acl/README.md) or rebuild them if the cluster has retired those work directories. Use the new job IDs in place of the original three when applicable. Run from a clean checkout of the tested revision with the referenced upstream objects present.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=ed382dde768abf29e4fed75a6846517a447faa78,CASE=addition,SERIAL=376070,LEGACY=376072,MPI=376071 rust/pbs/upstream_cases.pbs
(cd rust/reports/9adf && sha256sum -c logs.sha256)
```

See the [submissions](queue.tsv), [queue samples](scheduling/decisions.tsv), [PBS accounting](receipts.tsv) and [successful transcript](376201.log.txt). Logs omit trailing whitespace. The [case driver](../../tools/upstream_cases/addition.py) writes individual commands, outputs and diagnostics under each job directory.
