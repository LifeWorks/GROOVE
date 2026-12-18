# Five-type serial checkpoint exchange

Solver `ccdd768ba5fce4b3b453cfd373655e9124bae569`. Serial C++ `8159fc9`
with GSL on PBS queue `kevlishvili`. See the
[one-step example](../../README.md#five-type-serial-restarts) and
[reproduction commands](../../TESTING.md#five-type-serial-restarts).

## Supported model

The fixed `parmscross` box has two direct membrane binders, `f` and
`ap2`, and two indirect partners, `e` and `clat`. The reference
population has 292 explicit bodies and 10,000 implicit carriers.
The 17 products include a conditional `tt` link, three adapter targets
and six leg products sharing an observable. The topology check
excludes the separate dual-binder layout that also has 17 products.
Only the fifth type can carry a transition table in this model.

The [earlier probe](../09c49ae179c4/README.md#five-type-experiment)
found a reverse-rate mismatch. For `tt` the first converted intrinsic
off-rate is about 1.0002653992808688. The fallback row stores 1.0.
The new serial writer retains each row's value, while population
sampling continues to use the first rate. Neither the native v14
layout nor the default neighbor search changed.

## Ten-step comparisons

| Comparison | Coverage | Result |
| --- | ---: | --- |
| Fresh Rust runs against continuous C++ | 35 models with 385 frames | Full GSL bytes at all 350 updates match. Four cases cross six-decimal boundaries. |
| [C++ checkpoints read by Rust](imports.tsv) | 350 imports at updates 1–10 | All printed frames, GSL states and output tables match. |
| Native resume and serial re-import | Same 350 checkpoints | Both paths reproduce the direct trajectory. Native final checkpoints are byte-identical to direct import. |
| [Original C++ reader](paired.tsv) | 105 starts with three inputs each | All RNG and table comparisons pass. All 105 conversions and 96 independently generated pairs reproduce the stock trajectory exactly. |
| [Execution modes](parallel.tsv) | 35 × 5 | All split runs match the unsplit native state. |

Every numbered fresh and converted checkpoint carries the same 500
lifetime rows and 500 × 500 matrix as its C++ counterpart, ignoring
only spaces at the ends of rows. The import checks include 1,925
frames and 1,575 post-import random states per path. Step 10 checks
the endpoint without making another draw. Copy numbers, bound pairs,
events and observables are compared over the remaining interval.
Resumed transition outputs also print an initial block. Compare the
initial state in the saved text and the final block at shutdown.

The stock reader starts at updates 1, 2 and 5 with its own original
pair, a Rust conversion and an independently generated Rust pair.
The three continuations agree on all 770 subsequent GSL files, final
GSL bytes, transition and lifetime data, copy numbers, bound pairs,
events and observables. The `uninterrupted_rng` flag answers a
different question. Only **10 of 105** original C++ reloads matched
the terminal RNG of uninterrupted C++. Keep `restart.rsdat` for
exact continuation across Rust execution modes.

### Printed coordinates

The [rounding log](rounding.tsv) contains 18 fresh trajectory values
and 42 generated-reload trajectory values. Six entries repeat in
the final XYZ files. Stock reload trajectories retain repeated final
frames. Each changed coordinate prints one unit apart at six decimals.
The largest difference in the corresponding text checkpoint values
is below 6.76e-8 nm. The comparator restricts exceptions to observed
case, start, update, coordinate row and axis, verifies both rounded
values and enforces a 7e-8 nm bound. Coordinate rows are zero-based
within a frame and axes are numbered 1–3. No exception applies to
direct imports, stock conversions or comparisons between Rust modes.

### Cross-mode recovery

Import update 1 and split at update 8. Compare serial, Rayon with 1
and 4 workers, MPI with 4 ranks and hybrid with 2 ranks × 2 threads.
MPI uses local contacts. Compare the full output directories for
both segments, restore from the preceding mode's snapshot and
check a final return from hybrid to serial. Each final native hash
must equal the unsplit result. This is a single-node correctness test.

## Longer controls

The [100-step checks](long.tsv) use `join12`, `cycle13`, `cycle22`
and `leg1break` at seed 123 and the 292-body population at seeds
17 and 123. Each native split at step 50 reproduces the uninterrupted
final snapshot. Every tenth step checks the complete matrix and
lifetime output, RNG, printed coordinates and counts. All 60 sampled
imports passed. All 41,260 sampled coordinate rows were identical.

The [continuation checks](resume.tsv) include those six fresh runs
and 18 restarts at updates 10, 50 and 90. Each restart advances to
step 100 directly, through a native snapshot and via a serial
re-export. Across the fresh and direct paths, all 1,524 frames and
150 post-start sampled RNG files match continuous C++. The two
additional paths match the direct trajectory and tables, and the
native final checkpoint matches byte for byte.

These results cover short finite trajectories in serial neighbor
order. They do not establish long-time statistical agreement or
support for side anchors, multiple anchors per particle, cluster
retries or changes in population.

## PBS evidence

| Job | Purpose |
| --- | --- |
| 311340 | C++ executable, SHA-256 `293ab45e813a8a521d83504d3f84af5e3a35c7285d66ea276ab95246a58a017b` |
| 312107 | Original ten-step traces, models and paired checkpoints |
| 315277 | Initial run to locate rounding crossings |
| 315279 | Repeated matrix with restricted exceptions and saved RNG comparisons |
| 315280 | Three-type conditional adapter regression |
| 315281, 315282 | Archived release tests and offline serial build |
| 315283, 315284, 315287 | Rayon, hybrid and standalone MPI checks |
| 315285, 315286, 315289 | Older surface and two-site assembly imports |
| 315288, 315290 | Implicit dimers and binding order |
| 315291, 315292 | Indirect and axial networks |
| 315293 | Five-mode recovery |
| 315294, 315296 | Six longer runs and continued imports |

The longer jobs reused the release executable from 315277 after
checking its source tree. The [core hashes](core.sha256) match the
formal matrix. The [example input](join12.inp) comes from 312107
with trailing whitespace removed. Small fixtures use four bins after
checking that all discarded cells and lifetimes are empty or zero.
Both PBS matrices use the original 500 bins.

All jobs listed above passed. The archived release suite ran 512
tests. The offline serial job built with an empty Cargo home and
verified a split restart. The two longer scripts now also reject
coordinate or summary mismatches at job exit. These final checks
were tested against the saved tables, truncated tables and altered
fields after the jobs completed. The simulation commands are unchanged.

Run `bash rust/reports/ccdd768ba5fc/verify.sh` from the repository
root to validate table coverage, hashes and differences. Add
`--local` to check the retained jobs and regenerate the reduced
fixtures in a temporary directory.
