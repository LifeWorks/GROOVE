# Conditional adapter exchange with the serial reader

Solver `09c49ae179c4c105c5ad4927e97cd22e59c95a72`. Stock executable
`8159fc9` with GSL, PBS queue `kevlishvili`. See the
[one-update example](../../README.md#conditional-adapter-restarts)
and [reproduction steps](../../TESTING.md#conditional-adapter-restarts).

## Scope and interpretation

The fixed `ap2cla` system has a single carrier species, an adapter and
a seven-site partner. One adapter site must already be occupied before
a second site can bind a target. All three targets, six leg products,
a common `leg` observable and the inactive center exclusion participate
in serial exchange. The three templates use 12 free species IDs and
11 product IDs. The native checkpoint format remains v14.

`countTransition = false` suppresses the matrix and lifetime data.
The original serial writer still records `transitionMatrixSize = 50`
in the template and emits the time and two section headers in the
output file. Rust previously discarded the value in favor of 500.
The writer now keeps the declared width and rejects a value outside
the C++ signed integer range before creating the output directory.
This change requires no transition table allocation when disabled.

## Results

| Comparison | Coverage | Result |
| --- | ---: | --- |
| Fresh runs | 37 models, 407 frames and 370 GSL files | Exact printed coordinates and RNG bytes |
| [Original checkpoint imports](imports.tsv) | 370 starting points, updates 1–10 | Zero failures |
| Intermediate Rust checks | 2,035 frames and 1,665 post-import random states per path | Direct import, native resume and serial re-import agree with continuous C++ |
| [Three-way stock reloads](paired.tsv) | 111 starts, 814 subsequent GSL files per input source | All three inputs produce the same trajectory, final coordinates, RNG and five tables |
| [Execution modes](parallel.tsv) | 37 models × 5 modes | Byte-identical output trees and final native checkpoints |

The original inputs use seeds 1–8 and 123. The arm suffix identifies
the seed. `arm1held_2` captures at update 1 and forms an adapter link
at update 2. `arm1break_2` releases the link at update 3. In
`arm1gated_2` the adapter remains free at updates 1 and 2. The
[example input](arm1held_2.inp) is the short Rust control from 312097
with trailing whitespace removed. The fixture tests exercise all three
arm positions and both identical-site and distinct-site leg reactions.

Frames include the starting update. Step 10 checks an endpoint without
any additional draws. The C++ reference repeats its final trajectory
frame on shutdown. The fresh comparison checks this duplicate and
compares the remaining eleven frames. No adapter rounding allowances
were needed. Copy numbers, bound pairs, event bins and observables
are compared with continuous C++ over the corresponding output range.
The transition file has headers only.

### Why three stock reloads per start

At steps 1, 2 and 5 the original executable reads its own pair,
a Rust re-export of that pair and the pair from an independent fresh
Rust run. All three C++ continuations match each other. Only **3 of 111**
original reloads preserve the terminal RNG of uninterrupted C++.
These are `far` at step 2 and `join13` at steps 1 and 2.
The `uninterrupted_rng` column records that separate comparison.
Use `restart.rsdat` with the same input and neighbor mode for exact
Rust continuation.

Each execution mode imports step 1, saves at step 8 and finishes at 10.
The modes are serial, Rayon with 1 and 4 workers, 4 MPI ranks and
2 ranks with 2 workers per rank. Each reads the previous mode's native
checkpoint and serial also reads back the hybrid checkpoint. All
final snapshots agree with an unsplit run. These single-node checks
use `--serial-neighbors`. They do not measure scaling, establish
long-time statistics or test the default neighbor search.

## PBS evidence

| Job | Purpose |
| --- | --- |
| 311340 | Original C++ binary, SHA-256 `293ab45e813a8a521d83504d3f84af5e3a35c7285d66ea276ab95246a58a017b` |
| 312097 | Uninterrupted adapter controls and original serial pairs |
| 314936 | Preliminary adapter matrix before adding transition header comparisons |
| 314939 | Complete adapter matrix, including intermediate frame and RNG checks |
| 314940, 314941 | Archived release tests and clean offline build |
| 314942, 314943, 314946 | Rayon, hybrid and standalone MPI regressions |
| 314944, 314945, 314948 | Single-rule surfaces, two-site and typed assembly regressions |
| 314947, 314949 | Implicit dimers and binding order |
| 314950, 314951 | Earlier indirect and axial controls |
| 314952 | Adapter cross-mode recovery |

From the repository root run `bash rust/reports/09c49ae179c4/verify.sh`
to check the archive, case coverage, RNG outcomes and mode digests.
Add `--local` on this cluster to compare against retained PBS logs,
source hashes, earlier results and the original fixtures. The
[previous report](../823eb50c694f/README.md) lists the separate
rounding exceptions for the indirect and axial controls.

## Five-type experiment

This experiment ran in an isolated copy of the solver. The default
binary at `09c49ae` still rejects five-type serial exchange. Use
native checkpoints for this family.

Job 314953 enabled reading the five-type layout only in the scratch
build. All ten trials stopped at record 848 of the binary reaction
section. The `tt` product uses different intrinsic off-rates after
conversion. Its first row has rate 1.0002653992808688 and the
unconditional fallback has rate 1.0. A single stored product rate
cannot reproduce both entries. The [diagnostic patch](five-type.patch)
keeps the row value for serialization and leaves the previously
validated first-rate population sampler unchanged. It also enables
the 17-product layout with a transition table on the fifth type.

The next diagnostic, 314954, built that patch and checked the next
frame and GSL bytes from steps 1 and 2 for five models. Job 314956
added table comparison and C++ reloading. Job 314957 expanded those
checks to [all 35 models](five-type.tsv), including the 292-body
population. All **70 one-update trials passed**.

- Import each original pair at update 1 or 2 and advance to 2 or 3.
  Compare the printed coordinate rows, LP64 GSL bytes, 500 lifetime
  rows and all 500 × 500 transition matrix cells at the resulting step.
- Continue the original C++ program from its own checkpoint at that
  step and from the Rust re-export. Compare its trajectory, final
  coordinates, final RNG, transition and lifetime output, copy counts,
  pair and event tables and observables byte for byte.

Reproduce on PBS from the repository root. Use a successful serial
reference and corresponding `cross.pbs` traces. Wait for the build
to succeed and substitute the returned build ID for `314954.bcm11`.
The build applies the archived changes only inside its job directory
and checks all 63 sources against [the experimental manifest](five-type.sha256).
Job 314958 repeated this build from the archived patch. The resulting
executable and the one used for 314957 have the same SHA-256 digest,
`39b4d36dfb8bc313232bd3148e5ec25b50fa45d1174bfadbdfe91d87aa7a8929`.

```bash
qsub -q kevlishvili rust/reports/09c49ae179c4/build_probe.pbs
qsub -q kevlishvili -v SOURCE_JOB=311340.bcm11,CROSS_JOB=312107.bcm11,RUST_JOB=314954.bcm11 rust/pbs/cross_restart.pbs
```

These trials omit later import points, fresh Rust-generated pairs
and cross-mode recovery. See the [next checks](../../PLAN.md#next-serial-checkpoint-tests)
before extending the supported set.
