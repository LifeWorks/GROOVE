# Stage 9aw — natural collisions, lifetime distributions, TX1 and MPI

Solver `7a44d4797da7`. Reference isolation and cross-mode check
`02f5926c5b3c`. See [PBS recipes](../../TESTING.md#natural-collisions-and-tx1).
Run `bash rust/reports/7a44d4797da7/verify.sh` from the repository root.
Add `--local` to compare archived evidence against the original PBS jobs.
The initial experiments ran from working snapshots before the solver
commit. Jobs 315634–315640 used the committed solver. Job IDs below
have suffix `.bcm11` and run in `kevlishvili`.

## Natural contacts

315623 sampled 3 or 5 particles at spacings 17 or 23, with either
original association rates or the accelerated pair 100 and 50. Each
layout ran seeds 1–128 for 100 steps. All 1,024 final snapshots matched
after resuming at step 50. The private probe logged the actual neighbor
lists' lengths, including virtual carriers only for the threshold.
[Counts](threshold.tsv) exclude replay. There were 72,978 sweeps with
physical contacts and 23,613 redraws. Of 4,032 sweeps involving a movable
dimer, 320 retried, for 670 redraws.

| Entries | All sweeps | Including a movable dimer | Substeps |
| --- | ---: | ---: | ---: |
| 29 | 122 | 6 | 1 |
| 30 | 107 | 2 | 1 |
| 31 | 95 | 8 | 10 |

[Paired replay](paired.tsv) in 315633 selects 11 targets. Five match
the C++ trajectory and every RNG file through the following step. In
the seed 109 case a second, carrier-only C++ list has length one.
Seed 16 matches at step 5 and diverges at 6. Five targets already
differ before reaching the threshold, including two from the same
seed 52 trajectory. For seed 22 the uninstrumented C++ output agrees
with the probe. The first frame after simultaneous captures has
unbound sites 3.856 nm apart for a 5 nm exclusion distance
([#32](https://github.com/LifeWorks/GROOVE/issues/32)). Preserve the
Rust overlap check. The other first differences need individual
diagnosis. These targeted cases cannot estimate a population error rate.

315635 independently traced [long-run contacts](turnover.tsv).
The largest movable member count in the colliding pair was 1, 2, 3 or
4 on 6,881, 1,324, 348 or 21 retries respectively. On 13 of the
single-body pair retries the prefix also redrew larger bodies.
[Threshold rows](boundary.tsv) include a tetramer at 29, two trimer
sweeps at 29 and one trimer sweep at 31. Those four sweeps required
no retry. A five-member complex was present during the experiment
without a recorded five-member collision retry.

## Slow dissociation

315626 and 315635 produced byte-identical [observations](observations.tsv.gz).
315619 matched after dropping the later site records. All runs used
16 seeds, 30,000 steps each at 3 µs, surface off-rate 1,000 per second,
and a native restore every 5,000 steps. At each nonterminal restore
the following eight snapshots were compared with a clone. The probes
omit these extra transitions. Each row begins with record type and seed.

* `age` tracks uninterrupted attachment at any site per particle.
  `site` tracks uninterrupted occupancy of a specific particle endpoint.
  The remaining columns are first occupied step, observed duration in
  steps and event flag. An event means absence at the next observation.
  Release and recapture within one step are indistinguishable.
* `population` gives zero-based block, live count, attached particle
  count and frequency. `group` gives size and accumulated group-steps.
  The size-weighted exposure agrees with live counts for every seed.
  `edit` gives eligible count before the step, births, deaths and
  frequency. There were 332,180 eligible particle-steps, 87,083 births
  and 86,292 deletions.

[Kaplan–Meier estimates](survival.tsv) pool spans across seeds.
The risk set includes same-duration censoring until after events.
There were 7,811 completed and 2,382 right-censored site spans.
The site median was 3,245 steps (9.735 ms). All 798 particle spans
were censored at the end of observation. Whole-particle median and
mean detachment times remain unknown. Repeated endpoints are dependent,
and the [population distribution](population.tsv) is still shifting.
These are descriptive results without independent-event confidence bounds.

| Steps | Mean live | Mean attached | Live p05 / median / p95 | Peak |
| --- | ---: | ---: | --- | ---: |
| 1–10,000 | 9.842 | 9.150 | 2 / 10 / 20 | 29 |
| 10,001–20,000 | 26.366 | 25.678 | 15 / 26 / 38 | 47 |
| 20,001–30,000 | 42.534 | 41.838 | 28 / 42 / 56 | 66 |

315618 exposed a stale graph in the analysis
([#30](https://github.com/LifeWorks/GROOVE/issues/30)). Only the
eligibility calculation uses the pre-step graph now.

## Archive exchange

315620 enlarged the plane to 200 × 200 × 100 with 20,000 lipids,
1,200 adapters and 400 coat particles. [Three v16 imports](exchange.tsv)
match native and text continuations, including coordinates and the
remaining RNG states through step 3. Step 3 has no future steps.
Stock C++ reads both step-1 copies. The rebuilt reader also continues
the original step-2 pair to step 3.

315627 relinked the modified files. 315634 ran the [same matrix](tx1.tsv)
with a full `make serial` build. The new TX1 extension fixes the omitted
site, contact radius, site density and diffusion for future text archives
([#25](https://github.com/LifeWorks/GROOVE/issues/25)). Historical text
still requires a matching model. See [usage](../../README.md#spherical-compartment-inside-a-box).
The first test harness collided with its own directory
([#31](https://github.com/LifeWorks/GROOVE/issues/31), 315625).

The 16 old step-1 pairs and four new cases cover exterior cd2,
interior cd3, interior td1 and a 4+6 mixed td2 population. New cases
use sigma 1.2, D 2 and density 0.03. C++ continuations from original
and Rust-converted pairs match trajectory, copy and event tables.
RNG files match through step 10, including a second C++ reload.
Rust checked the C++ step-2 TX1 export through step 3 except for
`outside3`, which violates a closed wall
([#13](https://github.com/LifeWorks/GROOVE/issues/13)). Both readers
reject four damaged extensions. C++ also rejects missing paired input
and a different rate for legacy data. Pre-fix binaries remain unsafe.
315641 replayed 32 historical diagnostic rows. 315642 reproduced the
311340 binary exactly after pinning the historical driver and reader
([#33](https://github.com/LifeWorks/GROOVE/issues/33)).

## P5 and hybrid timing

315624 and 315628 used one host (gpu014), four allocated CPU slots,
core binding and three rotated repetitions per configuration. Median
wall seconds include process startup and output. The input was the
reversible one-site example at 65,536 copies, seed 123. Every timed
directory matched the corresponding serial run, including native
snapshots. Baseline binaries came from 315610, new binaries from
315621. The short and long jobs used different rotation strides.
See the [48-step](results-48.tsv) and [256-step](results-256.tsv) records.

| Ranks × threads | 48 old | 48 new | 256 old | 256 new |
| --- | ---: | ---: | ---: | ---: |
| MPI 4 × 1 | 1.29 | 1.30 | 2.80 | 2.59 |
| Hybrid 2 × 2 | 1.40 | 1.48 | 3.46 | 3.26 |
| Hybrid 1 × 4 | 1.36 | 1.38 | 3.13 | 3.13 |
| MPI 1 × 1 | — | 1.40 | — | 3.15 |
| Serial | — | — | — | 2.28 |

Four ranks used 7.5% less time at 256 steps, and 2 × 2 used 5.8%
less. Serial was fastest. No gain was observed at 48 steps. Three
repeats on one host do not establish general scaling. The timings
combine the changes. They cannot separate communication and sampling
costs. State decisions for eligible resident binary switches are
distributed by ID. Other event classes still need replicated or
rank-zero decisions. Remote motion skips Gaussian scaling while
preserving the rejection sequence and full stream on every rank.

## Regression

315636 passed 534 release tests including ignored cases and doctests.
315637 verified 23 MPI cases plus error paths. 315638 verified 25
Rayon models at 1, 2 and 4 workers. 315639 verified 21 hybrid restart
comparisons and seven returns to pure MPI. 315640 passed empty-cache
offline serial build and continuation. 315643 used 5,003 copies with
frequent switches, MPI 3 → hybrid 2 × 2 and hybrid 2 × 2 → MPI 4.
Both prefix and suffix directories matched serial. 315621 and 315622
were preliminary hybrid and MPI checks.
