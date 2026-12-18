# Three-type checkpoint exchange

The baseline is serial C++ at 8159fc9, executable from PBS job 311340.
The Rust exchange implementation is b88b75f with CLI tests in 69a2465.
The final comparison build is 9b2425a. All job IDs in
this report have suffix .bcm11. CPU work ran on the kevlishvili queue.
The comparison uses the opt-in C++ neighbor order. The default search
can include additional physically reachable contacts.

Run these commands from the repository root. The second also needs the
retained PBS output directories. See the [test procedures](../../TESTING.md#typed-two-site-restarts)
to repeat the computations with fresh job IDs.

```bash
bash rust/reports/9b2425ae5ec2/verify.sh
bash rust/reports/9b2425ae5ec2/verify.sh --local
```

## Checkpoint coverage

Job 314273 generated the stock references. Job 314330 checked 100
imports from steps 1–10 and 30 three-way C++ restarts from steps 1,
2 and 5. See [imports.tsv](imports.tsv) and [paired.txt](paired.txt).
The tests cover three distinct products, including a reversed particle
order, rebinding and two joins in one step. Four cases retain the
original per-type transition tables. Six use copies without statistics.
Separate job 314270 exercised all ten cases with statistics disabled.

The exported format preserves each product's dissociation order.
A scheduled GSL file carries no iteration ID. Always keep each numbered
file with its original text file. Transition durations are compared in
seconds in the stock output and stored in whole steps in Rust.

## Longer trajectories

Each job uses six 1,000-step trajectories. Samples are 100 steps apart.
Each of the first five flags compares the two fresh trajectories. They
cover GSL state, XYZ at six decimals, copy counts, pair and event
counters, and the full transition and lifetime table. The final flag
compares the same-step C++ import to the stock observation. A successful
import is independent of how the two fresh simulations evolved.

| Job | Evidence | Matched samples | Readable samples |
| --- | --- | ---: | ---: |
| 314289 | [Initial run](initial.tsv) | 6/60 | 59/60 |
| 314298 | [Joint reflections, serial placement and release validation](wall.tsv) | 42/60 | 60/60 |
| 314310 | Previous direct bond required for accepting a split during motion | 42/60 | 60/60 |
| 314329 | [Common owner before the split](long.tsv) | 57/60 | 60/60 |

All 60 final-build samples have identical random state, copy numbers,
pair and event counters, transition matrices and lifetime tables. The
three text differences are at intrinsic seed 17, steps 400, 600 and
900. All six endpoints agree at step 1,000. All six Rust runs also
resume exactly from their native midpoint.

Jobs 314337–314342 wrote XYZ and counts at **every step** including
step zero. See [frames.tsv](frames.tsv). Counts matched for all 6,006
frames. Among 11,702,691 printed coordinate rows, 371 differed, all
in the 999-particle case. Seed 17 accounts for 368 rows and seed 123
for three. The maximum Euclidean difference was about 1.415e-6 nm
at six printed decimals. The limit used for this diagnostic was
2e-6 nm. All final GSL streams agreed. These tests do not establish
bitwise position equality or agreement beyond these workloads.

The initial job exited 1 after recording all rows because an intrinsic
seed 1 checkpoint failed at step 500. The free sites on particles 607
and 837 were 0.99999997568116 nm apart at a 1 nm contact. The C clocks
of both components were 500 and the detached singleton had all three
clocks at 500. Job 314298 additionally compared the two restored
continuations through step 501. All six Rust continuations from step
500 matched their own uninterrupted native snapshot at step 1,000.

Job 314292 isolated the first intrinsic seed 17 mismatch at step 60.
A join between A slot 332 and C slot 964 required joint reflection at
the upper wall. The previous XYZ frames matched. An independent
placement difference already existed at frame zero for macro seed 1.
The serial generator tests every destination site for a reactive type.

After correcting those two paths, all 30 macro samples matched.
Jobs 314306, 314307 and 314308 found the first intrinsic differences
in the following updates. The three affected particles had stationary
centers in the stock output. Rust discarded the step's physical changes.

| Seed | Step | A | B | C |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 444 | 147 | 619 | 973 |
| 17 | 310 | 193 | 462 | 952 |
| 123 | 571 | 77 | 339 | 941 |

The private diagnostic build in 314319 reported site distances
0.999999975720923, 0.999999975369997 and 0.999999975226591 nm.
Each pair consisted of the two free ends of one chain. Cutting another
bond left the two ends in different frozen components. Testing for a
direct bond missed all three cases. The solver now checks common prior
ownership, separate frozen components and the split clocks, retaining
the relative tolerance of 1e-7 for these contacts. Unit tests keep
unrelated components, stale clocks and deeper overlaps outside this
exception.

## Regression coverage

Job 314335 compared [15 mode and input combinations](parallel.tsv)
on the new models. It also compared the complete output after returning
from hybrid to serial. The five modes share the same native digest for
each case.

The 9b2425a source files are identified by [core.sha256](core.sha256).
Job 314331 rebuilt a Git archive offline and passed all 496 release
tests, including the 57 omitted in the 439-test local run.
Job 314334 used an empty Cargo home for serial compilation. Job 314332
checked 25 Rayon cases at 1, 2 and 4 workers. Job 314333 covered 21
hybrid continuations and seven returns to pure MPI. The general MPI
suite also passed at the preceding c371d2b revision in 314316. The
[1–64 worker performance report](../8c938223ce1d/README.md) records a
separate revision and workload. No performance claim follows from
these restart controls.

Earlier exchange regression jobs used the same typed reader and writer
at b88b75f. Job 314277 covered 480 single-type imports and 48 three-way
C++ comparisons. Job 314278 covered 200 implicit imports and 60 three-way
comparisons. The stock executable's own restarted stream still differs
from its uninterrupted stream in all 60 cases, as discussed in the
[implicit controls](../../TESTING.md#single-rule-implicit-surface-restarts).
Job 314279 reproduced the previous [growth results](../862475ae9e0a/README.md)
including the 79 high-rate weight discrepancies.
