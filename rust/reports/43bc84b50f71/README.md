# Conditional two-site checkpoint exchange

Solver `43bc84b` preserves the encounter history when the other site
on a particle binds. In the `conditional-join` control, A and B bind
in step 1 while A and C have already been evaluated as free particles.
At step 2 the A+C association rate changes from 1 to 10,000,000.
Using the old mobility and rate for the previous encounter keeps the
A+B bond alone at step 2, as in the stock run. Losing that record led
to an extra A+C bond at step 2 and a ring at step 3. The regression
covers fresh, native, C++ and converted starts.

Each reversible product stores its ordered forward and reverse rate
rows, including auxiliary sites required to be free or occupied.
Omitted sites impose no condition. This work covers fixed populations
in a reflecting box with one partner per reactive site, one release
rate and one loop multiplier per product. The native format is unchanged.
Old files cannot recover previously discarded encounters. Comparisons
used `--serial-neighbors`, which can skip reachable interactions.
Keep the default neighbor search for ordinary runs.

## Results

All IDs below have the suffix `.bcm11`. The CPU jobs used the
`kevlishvili` queue and the stock C++ binary from 311340. Reference
job 314431 retained the ten [earlier controls](../9b2425ae5ec2/README.md)
and added six conditional cases with per-type transition tables.

| PBS job | Comparison | Result |
| --- | --- | --- |
| 314432 | [Imports at steps 1 through 10](imports.tsv) and [three-way C++ continuations](paired.txt) at steps 1, 2, 5 | All 160 imports and 48 comparisons passed, including 60 and 18 conditional cases respectively. |
| 314433 | [Nine runs of 1,000 steps](long.tsv) with seeds 1, 17, 123 and a native restart at 500 | All nine final Rust checkpoints matched continuous runs byte for byte. All 90 stock imports passed. |
| 314442–314444 | [Every frame of the three conditional runs](frames.tsv), 300 particles each | Both count files matched for all 3,003 frames, including initial frames. All three final RNG files matched. |
| 314440 | [Six inputs in five execution modes](parallel.tsv) | All 30 comparisons passed, along with six returns from hybrid to serial. |

The three C++ starts use a stock checkpoint, a Rust re-export of that
checkpoint and a checkpoint generated independently by Rust. The
parallel job reads stock checkpoints, changes execution mode at step 8
and checks the output directories and final native checkpoints. The
modes are serial, Rayon with one and four workers, four MPI ranks and
two MPI ranks with two Rayon workers each.

Every 100 steps, the GSL state, copy counts, pair counters and
transition matrices agreed in all 90 samples. All 30 conditional
XYZ samples matched exactly. The other 60 rows reproduce the earlier
results, including XYZ text differences in the 999-particle intrinsic
control at seed 17, steps 400, 600 and 900. Checkpoint readability
and agreement of independent trajectories are separate checks.

The dense conditional comparison found three differences in 2,702,700
printed coordinate rows. Seeds 1, 17 and 123 differed at steps 383,
746 and 474 respectively. Each Euclidean distance was about 1e-6 nm,
within the 2e-6 nm threshold. The runs do not establish equivalence for
other seeds, shared-site competition or long-time distributions.

## Regression checks and provenance

Job 314434 passed all 498 release tests from the committed tree. Job 314435
built serial offline with an empty Cargo home and resumed a native
checkpoint. Job 314436 checked 25 Rayon cases. Job 314437 checked 21
hybrid restarts and seven returns to MPI. Job 314439 passed 480
single-type imports and 48 three-way comparisons. Job 314438 passed
200 single-rule implicit imports and 60 three-way comparisons. In
all 60 implicit cases the stock C++ continuation differed in random
state from continuous execution, as [previously recorded](../../TESTING.md#single-rule-implicit-surface-restarts).
The [79 high-rate weight differences](../862475ae9e0a/README.md)
remain outside this change.

Jobs 314431–314433 started while the changes were in the working tree
at `4e5b332`. The [source checksums](core.sha256) match all 63 core
files in the two Rust builds, the Rayon and hybrid builds, and the
release validation tree archived from `43bc84b`. The frame jobs reuse
the executable from 314432. The comparison script for these three
jobs adds the conditional population size to the existing controls.

Run the first command from the repository root to check archived
checksums, case coverage and differences. The second also compares
retained PBS outputs, source files and the step 1 and 2 fixtures.
See [the test instructions](../../TESTING.md#conditional-two-site-restarts)
for fresh jobs.

```bash
bash rust/reports/43bc84b50f71/verify.sh
bash rust/reports/43bc84b50f71/verify.sh --local
```
