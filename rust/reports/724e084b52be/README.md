# Competing partners at a shared site

Rust `fda8357` added serial C++ checkpoint exchange for a site with
multiple possible partners. Two mismatches in longer trajectories led
to changes in the motion and association code in `724e084`. All
comparisons here use `--serial-neighbors`. This option follows the
original cell ordering and can miss reachable contacts. The default
neighbor search and native checkpoint version are unchanged.

## Reading and writing checkpoints

In the new controls C(c1)+A(a1) is declared before A(a1)+B(b2).
C++ writes A(a1)'s partner species in ascending order (3, 4), while
the reaction IDs remain in declaration order (0, 1). Reaction 0
corresponds to species 4. On import, Rust checks each list separately
and checks the occupied species against its product, both ends of the
link and the ordered sampling list. The tests include inconsistent
product IDs, reciprocal sites and template lists.

This stage covers fixed populations in a reflecting box with two
stateless sites per type. The two endpoints of a reversible product
must differ in type or site. Each product needs a common release
rate and loop multiplier. General reaction networks, indistinguishable
endpoints and implicit-surface networks are outside this comparison.

## What changed after the first comparison

All job numbers have suffix `.bcm11`. Jobs ran on CPU slots through
PBS in `kevlishvili`. Job 314811 generated the reference cases from
the stock C++ executable in 311340. The [initial comparison](initial.tsv)
in 314813 passed every same-step import, but 14 of 30 shared-site
samples had a different stream. Jobs 314822–314824 compared the
intermediate frames to identify the first divergence.

* At step 217 with seed 17, the proposed A+B pose put A's second
  site about 0.715 nm from another particle's second site. Rust had
  only checked external site overlaps for a single type. The reference
  rejects this join. The solver now checks the sum of the two template
  radii and tests the first component's sites against the reference
  1 nm limit. For the second component it checks available partners
  with the radius of their own reaction.
* At step 410 with seed 123, A at slot 13 bound B at slot 199.
  Another B at slot 170 proposed a move about 0.667 nm from the
  newly occupied A site. Looking up only the free sites after binding
  missed that conflict. The motion retry now includes those candidates
  from earlier in the same step. The first counter change had been
  two steps later.

Neither change adjusts the acceptance threshold. The two regression
tests in `assembly.rs` isolate the failures with three particles.

## Reproduction

Run from the repository root. The second command needs the retained
PBS directories. See the [test guide](../../TESTING.md#competing-two-site-partners)
for new submissions.

```bash
bash rust/reports/724e084b52be/verify.sh
bash rust/reports/724e084b52be/verify.sh --local
```

Jobs 314812 and 314842 both passed [200 imports](imports.tsv) across
20 cases and [60 C++ comparisons](paired.txt). At steps 1, 2 and 5
the stock executable resumed its own output, a Rust re-export and
a checkpoint generated from a fresh Rust run. The four new cases
account for 40 imports and 12 comparisons.

Job 314843 repeated all 12 [1,000-step trajectories](long.tsv).
The 120 stock checkpoints loaded successfully. All 12 runs split at
step 500 produced the same final native checkpoint as a continuous
run. Random streams, copy and pair counts and transition tables matched
at all 120 samples. Printed XYZ matched at 117 samples. The three
exceptions at steps 400, 600 and 900 of the 999-particle intrinsic
control with seed 17 reproduce the [earlier comparison](../43bc84b50f71/README.md).
All 30 shared-site samples now agree in all six columns.

Jobs 314853–314855 used the executable from 314842. The [dense
comparison](frames.tsv) covers 300 particles, seeds 1, 17 and 123
and 1,000 steps per seed. Both partner types bound in all three runs.
The stock program recorded 56, 51 and 54 successful associations
respectively. Both count files agreed at every step. All 2,702,700
printed XYZ rows agreed exactly across 3,003 frames, and all three
final GSL states were identical. This checks printed coordinates
and these particular seeds. It gives no distributional guarantee.

Jobs 314842 and 314843 started with the motion fixes in the working
tree at `fda8357`. The only additional code in `724e084` is in the
unit test module. The local check compares the solver source to the
archived release validation tree after removing just those new tests
and checks all other core files against [their hashes](core.sha256).

## Execution modes and controls

Job 314851 compared [ten short cases in five modes](parallel.tsv).
Job 314856 added [two longer windows](windows.tsv) from the stock
C++ checkpoints retained by 314813. Seed 17 ran from step 200 to
300, changing mode at step 220. Seed 123 ran from 400 to 500,
changing mode at 420. Both windows include the original first
divergence. The configurations were serial, one and four Rayon
workers, four MPI ranks and two MPI ranks with two workers each.
All 60 mode comparisons agreed. Each case also returned from hybrid
to serial. At the end of each longer window, the printed coordinates,
counts and GSL state agreed with the original C++ run.

Job 314844 passed 501 release tests including the slow comparisons.
Job 314849 passed 480 single-type imports and 48 three-way restarts.
Job 314845 built serial offline with an empty Cargo home. Jobs 314846
and 314847 checked 25 Rayon cases, 21 hybrid continuations and seven
returns to MPI. Job 314850 passed the standalone MPI regression.
The single-rule implicit regression in 314848 agreed
on 200 imports and 60 three-way comparisons. Stock C++ still produces
a different random stream on restart in all 60 implicit controls.
Job 314852 reproduced the [600 high-rate frames](../862475ae9e0a/README.md)
exactly as archived, including the 79 previous weight differences
above 1e-12. No tolerance was relaxed.
