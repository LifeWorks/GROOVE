# Changing pair rates during rigid-body turnover

Solver `bcc7ae441f52cd5ba7d541fafa932861177b640e` supports consecutive
changes to reversible pair rates while one soluble template can be
created or removed. The four [grids](rates.tsv) use
`ac2241a169717b9f858b7d61282aca22f8fe3c0e` with the same solver.
PBS 318540 and 318541 passed 724 serial checks and 625 functional
checks, with overlap between the suites.

| Geometry | Labels | PBS | Starts | Births | Losses | Cuts with released pairs |
|---|---|---:|---:|---:|---:|---:|
| Box | none | 318546 | 144 | 1127 | 161 | 30 |
| Box | shared | 318549 | 144 | 1127 | 161 | 30 |
| Sphere | none | 318548 | 144 | 609 | 99 | 27 |
| Sphere | shared | 318547 | 144 | 609 | 99 | 27 |

Each grid crosses three widths (3, 4, 7 sites), two state layouts,
birth, loss or both, seeds 17 and 123, and four rate schedules.
Two files change rates at step one or two. The controls retune an
encounter, disable and reopen with macroscopic rates, release with
binding disabled, or return to the initial rates. Across the grids
144 starts retained contacts in v45 and 114 cuts preserved a released
pair. All 48 empty final populations were recovered.

PBS 318550 recomputed the evidence. All 1,728 native resumes matched the
final checkpoint byte for byte. The 2,304 Rust serial reimports used
the initial, intermediate, twice-edited and step-five exports. The
driver compared counts, labels, coordinates, trajectories, live IDs
and RNG files against the corresponding native continuation. The
288 paired label comparisons also matched the physical state.
These are Rust round trips using the serial format. Independent C++
turnover controls are in [9ha](../9ha/README.md) and [9fy](../9fy/README.md).

[Issue #234](https://github.com/LifeWorks/GROOVE/issues/234) covers
318542–318545. Supplying `--cpp-stage 0` for the original export
resolves a repeated rate table. Each grid keeps a negative control
with the stage omitted. Follow the [replay instructions](../../TESTING.md#rigid-turnover-rate-edits).
The original creation and removal rates stay fixed. Adding another
template to a growing population remains outside this path.
