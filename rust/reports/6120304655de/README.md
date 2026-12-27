# Explicit plane archives, cluster retries and simultaneous turnover

The solver at `6120304655debb52eea1e34eefdaba2cbe9f5e5a` includes
the v16 changes from `0948712` and the v15 orientation fix. Native
format versions and field order are unchanged. See the
[one-step CLI example](../../README.md#explicit-plane-serial-restarts)
and [test commands](../../TESTING.md#cluster-retries-turnover-and-v16-exchange).

## Collision retries

We compared 80 ten-update runs using `--serial-neighbors`. Seed 5
in the three-body series repeats the original prefix control. In 25
runs at least one collision required a redraw. All **68 retries** agree
on the physical endpoints, time step, substep and MT19937 cursor
before and after the redraw. The trajectories and copy counts agree
at all 880 printed frames including the initial frame of each case.
All 800 full RNG states match. The C++ writer repeats the final frame.
The checker verifies that copy before dropping it.

| Controls | Runs | Runs with retries | Retries | Identical ordered lists throughout |
|---|---:|---:|---:|---:|
| Adapter and one partner | 3 | 3 | 3 | 3 |
| Original three-body prefix | 1 | 0 | 0 | 1 |
| Two seven-site bodies, 17 nm apart | 12 | 3 | 4 | 1 |
| Adapter and two partners, seeds 1–64 | 64 | 19 | 61 | 64 |

The [ordered sweeps](sweeps.tsv) record one-based real particle slots
and zero-based sites. The [retry table](retries.tsv) gives zero-based
indices within each engine's last list. The three two-body adapter
controls hit entries 0, 1 and 2 respectively. On step 3 of `three3`,
substep 2 encountered indices 18, 14, 18 and 13 in order. The cursor
advanced from 245 to 295, 337, 379 and 425. Step 4 substep 7 moved
from 620 to 44 across the end of the 624-word block. Four retries
crossed this boundary in the complete sample.

In `dual5`, step 2, the pair `1:2-2:1` occurs at C++ index 5 and Rust
index 3. Both redraws advance from 111 to 143. C++ includes entries
for virtual slot 0. The lists also differ in reverse visits when one
side is fixed. The reference checks an uninitialized local `i2` in
[class_Cluster.cpp](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/classes/class_Cluster.cpp).
The 32 directed entries in the original prefix case trigger ten
substeps on this build. Counting the 16 distinct contacts would
trigger one. These comparisons apply to this reference build and
neighbor option. Other geometries could cross the threshold in
only one engine.

Each [case digest](clusters.tsv) covers ten GSL files followed by the
complete original trajectory and copy table. The [release replay](replay.tsv)
records the final native checkpoint hash after comparing the output
trees with the probe. The additional [Rust scan](scan.tsv) covers
240 geometry and seed combinations. Two starts at 14 nm (seeds 5 and
7) were rejected for overlapping free sites before the first step.
The other 238 completed. The scan includes cases from the
paired sample. Its 207 redraws are diagnostic and are counted separately.

## Turnover and recovery

The [model](../../tests/fixtures/anchor_turnover/model.inp) starts with
one seven-site body in a 1,000 nm cube and 9,000 available implicit
contacts. Each of 32 seeds advances 4,096 steps of 3 µs, or 12.288 ms
per trajectory. Every step checks that only free, unlinked bodies
disappear, new IDs extend the allocated range, irreversible attachment
persists and occupied plus free carrier counts sum to 9,000.
A native restart at step 2,048 reproduced all 65,536 remaining
snapshots across the seeds.

The [per-seed results](ensemble.tsv) contain 23,612 births, 23,384
removals and 246 first attachments. The largest population was 17.
Of 128,021 steps ending with an attached body, 3,552 also had both
births and removals. Only four had a **first attachment** in that
same update. Repeated attachment of another arm on a previously
attached body does not count toward this total.

| Seed | Step | First attached ID | New ID | Removed ID |
|---:|---:|---:|---:|---:|
| 4 | 3587 | 647 | 649 | 648 |
| 12 | 3238 | 609 | 611 | 608 |
| 16 | 3948 | 704 | 707 | 705 |
| 23 | 948 | 168 | 170 | 169 |

The [four events](concurrent.tsv) are preserved as
[before and after fixtures](../../tests/fixtures/anchor_turnover/).
[Five execution modes](events.tsv) resume each before file, compare
the whole output directory and reproduce the after file byte for byte.

The seed 4 event exposed a defect missed by the midpoint check.
At step 3,586 IDs 67 and 269 are linked. The old reader treated a
slanted capture arm as the normal and assumed equal site indices.
It also imposed a tighter roll constraint than the placement routine.
The observed normal difference was about 1.57e-7 radians, inside the
existing 1e-4 near-zero branch. The reader now uses the actual sites,
template normals in the stored poses and the same near-pole rule.
Tests reject wrong legs and a 0.002 radian roll that leaves endpoint
distance unchanged. The fixture bytes came from before this fix.

### Statistical checks

The [frequency table](distribution.tsv) groups updates by the size
of the eligible pool before removal, births and removals. The mean
birth count is 0.18066 per step. The removal probability for each
eligible body is 1 − exp(−0.3). Summing over all 91,454 eligible
body-steps gives 23,703.21 expected removals. The Poisson expectation
is 23,679.47 births. The verifier computes conditional binomial
frequencies for each eligible pool size, then combines the results.

| Events in an update | Observed births | Expected births | Observed removals | Expected removals |
|---|---:|---:|---:|---:|
| 0 | 109,469 | 109,408.30 | 109,734 | 109,407.08 |
| 1 | 19,704 | 19,765.70 | 19,417 | 19,748.64 |
| 2 | 1,795 | 1,785.44 | 1,801 | 1,800.02 |
| 3 or more | 104 | 112.56 | 120 | 116.26 |

The largest absolute standardized residual was 2.85. Each regression
limit is six nominal standard deviations using the sum of the
conditional indicator variances. These are diagnostics for this
source and removal model. They do not test equilibrium, independence
between bins or agreement with long C++ turnover trajectories.
After any ID retirement keep using native checkpoints.

## Explicit plane v16

The two size labels refer to parameter families. Each has 19 reduced
cases with one planar point, a two-site adapter and one or two
six-site soluble bodies. Cluster checking is disabled. The point has
a real slot, contributes to rigid-body drag and requires no implicit
reservoir. Its component can be planar with zero implicit links.
A surviving encounter at the free end of a newly captured adapter can
still carry the prior bulk diffusion and intrinsic rate. Reconstructing
that history requires agreement with the stored survival probability.

All [380 imports](imports.tsv) from steps 1–10 compare direct, native
and exchanged-text continuation. The driver checks occupied endpoints,
five output tables, coordinates and subsequent RNG states.
All [342 three-way continuations](paired.tsv) from steps 1–9 compare
C++ reading its original save, a Rust re-export and a fresh Rust save.
Every C++ reload also reached the uninterrupted final RNG state.
There were no coordinate exceptions. The [190 mode checks](parallel.tsv)
start at step 1, hand off the native checkpoint at 8 and reach 10
using serial, Rayon with one or four threads, four MPI ranks or two
ranks with two threads. The last handoff returns to serial.

The archive evidence covers the stateless three-template network.
Multiple planar points at production scale and v19 state switching
remain separate validation targets.

## PBS evidence

All new compute jobs used `kevlishvili` on bcm11. The original serial
build was 311340. The cluster, multi-anchor and explicit-plane
reference jobs were 312116, 312144 and 312162 respectively.

| Jobs | Purpose |
|---|---|
| 315512, 315530 | Private C++ and Rust probes on the v15 baseline and `0948712` respectively |
| 315517, 315529, 315551 | Rust-only geometry scans and replay of the expected initial rejections |
| 315518, 315528 | First successful v16 matrix and mode comparison |
| 315519, 315527, 315531 | Repeat ensemble with event IDs and native snapshots added in stages |
| 315533 | Failed restore at the seed 4 event before the orientation fix |
| 315535–315540 | v15 regression, 527 release tests including ignored cases, MPI, Rayon, hybrid and offline build |
| 315541, 315542 | Final turnover ensemble and explicit plane matrix |
| 315543–315546 | Four concurrent events, v16 mode handoffs, prior deletion controls and uninstrumented cluster replay |

Run `bash rust/reports/6120304655de/verify.sh` from the repository
root to check archived evidence without running simulations. Add
`--local` to compare retained PBS outputs, regenerate the C++ fixtures
and check [solver source hashes](core.sha256). The final jobs use
the same core sources. Earlier probes predate the reader fixes.
The release replay checks their trajectories against the final code.
