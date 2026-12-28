# Single-core performance at 2d0def16

**The catalyst workload fell from 6.5510 to 4.5495 seconds, 30.55% less time than the starting Rust build and 68.58% less than v0.2.0.** At the start it took 42.75% longer than optimized C++. The final Rust median was 39.7 ms below the C++ median of 4.5891 seconds. At a difference of 0.86% we consider the two programs effectively tied for this model. The planar and sphere runs took 5.95% and 13.02% less time than C++, respectively.

## Single-core timings

PBS [377057](377057.log.txt) ran all four programs on core 0 of [n046, AMD EPYC 7662](377057.hardware.txt). The [five-queue comparison](scheduling/decisions.tsv) shows which queues offered idle hosts at submission. The selected node on craven had all 128 cores available. The [allocation](scheduling/allocations.tsv) included eight cores for building. Simulations ran one at a time.

| Model | Steps | Optimized C++ 1.4 | Rust v0.2.0 | Start 8fb33ad5 | New 2d0def16 | vs start | vs v0.2.0 | New / C++ |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| planar | 2,000 | 1.1362 (1.1319–1.1381) | 1.9653 (1.9621–1.9657) | 1.1036 (1.1009–1.1112) | 1.0686 (1.0677–1.0739) | −3.17% | −45.63% | 0.941× |
| sphere | 1,000 | 0.8350 (0.8348–0.8370) | 1.3102 (1.3073–1.3154) | 0.8038 (0.8006–0.8976) | 0.7263 (0.7249–0.7287) | −9.64% | −44.57% | 0.870× |
| catalyst | 12,000 | 4.5891 (4.5829–4.5937) | 14.4810 (14.4775–14.5013) | 6.5510 (6.5397–6.5547) | 4.5495 (4.5414–4.5535) | −30.55% | −68.58% | 0.991× |

Each cell shows median wall time in seconds and the range of four timed launches. Negative percentages indicate less elapsed time. The last column divides the final Rust median by the C++ median. The [measurements](377057.cpu.tsv) and [summary](377057.summary.tsv) retain all timed observations, including the 0.8976 s sphere observation for the starting solver.

The final Rust program finished sooner than C++ in all four measured blocks for each workload. These observations apply to three fixed inputs on one core. They do not establish a speed advantage for other models, processors or parallel runs.

## Measurement and accuracy

* The [upstream executable](../9acl/README.md) at `64827a11` was compiled with GCC 11.5.0 and `-O3 -ffp-contract=off`. Rust 1.100.0 built [v0.2.0](../../releases/v0.2.0.md), [8fb33ad5](https://github.com/LifeWorks/GROOVE/commit/8fb33ad5874a210c585d7078c44b7a10a8f364d9) and [2d0def16](https://github.com/LifeWorks/GROOVE/commit/2d0def1663029a685d517b34128f9b92e81082f1) with release optimization level 3. The Rust programs used `--nerdss-1.4`. The [four program digests and nine inputs](377057.input-hashes.tsv) match the [C++ and release builds](../9adz/README.md), [preceding development solver](../9afj/README.md) and [functional checks](../9agi/README.md).
* The [driver](../../tools/upstream_cases/cpu_review.py) used seed 20260810 with the original model parameters and output schedules. Each program ran once in each launch position. There were 60 processes including 12 warmups. Elapsed time covers launch, initialization, simulation, ordinary output and shutdown. Preparation and comparisons are outside the timer.
* All [630 Rust file comparisons](377057.agreement.tsv) match the [42 reference digests](../9adr/376254.agreement.tsv), including trajectory and native restart. Each engine reproduced its own earlier count and final coordinate digests. All 15 upstream runs retained and verified the duplicate scheduled endpoint. Cross-language random trajectories can differ. [Separate controls](../9agi/README.md) cover file compatibility, conservation and equilibrium.

## Individual changes

The [starting profile](../9afk/README.md) and the [profile after six changes](../9afu/README.md) used core 0 of n049. Instrumented catalyst steps went from 6.684 to 5.087 s in total. Selection and motion went from 1.653 to 1.021 s. These profiles guided the changes. All timings in the tables use optimized builds without the diagnostic clocks.

Each row below compares two builds in the same PBS allocation. Negative values are reductions in median elapsed time. Use the direct comparison above for the combined effect. Individual percentages come from different baselines and hosts.

| Work / evidence | PBS | Planar | Sphere | Catalyst | Decision |
|---|---:|---:|---:|---:|---|
| [Ordered MT draws](../9afl/README.md) | 376985 | −3.58% | −1.37% | −2.75% | Retain |
| [Contact history map](../9afm/README.md) | 376990 | +0.41% | −0.17% | −2.75% | Retain |
| [Compact build, #638](../9afn/README.md) | 376994 | — | — | — | Build failed |
| [Compact search](../9afo/README.md) | 376996 | −0.66% | −0.02% | −8.97% | Retain |
| [Discarded draws](../9afp/README.md) | 377010 | −1.22% | −0.50% | −1.98% | Retain |
| [General polar triples](../9afq/README.md) | 377014 | +3.48% | −0.65% | −2.09% | Revert |
| [History build, #639](../9afr/README.md) | 377023 | — | — | — | Build failed |
| [Short contact rows](../9afs/README.md) | 377027 | +0.81% | −0.83% | −5.32% | Retain |
| [Mobile monomer pose](../9aft/README.md) | 377030 | −0.30% | −0.01% | −3.78% | Retain |
| [Dense neighbor order](../9afv/README.md) | 377034 | +0.75% | −1.00% | −4.05% | Retain |
| [Visible points and roles](../9afw/README.md) | 377038 | +0.11% | −5.87% | −4.32% | Retain |
| [First six pose attempts](../9afx/README.md) | 377041 | +1.16% | +0.03% | −2.48% | Retain |
| [Deferred free-site lookup](../9afy/README.md) | 377045 | −0.08% | −0.71% | −2.06% | Retain |

Ten of the eleven timed changes remain in the solver. The general polar sampler slowed the planar case by 3.48% and was reverted. The original failed builds for [#638](https://github.com/LifeWorks/GROOVE/issues/638) and [#639](https://github.com/LifeWorks/GROOVE/issues/639) remain in the records. Jobs 376996 and 377027 verified their respective fixes. Of the 23 PBS jobs this round, those two earlier builds exited with code 101 and the other 21 completed successfully. All eight jobs for the frozen solver passed.

## Recheck

Run `python3 -B rust/reports/9agj/check.py` from the repository root. It checks the ten retained comparisons against the final binary, verifies job records, launch order and outputs, and recalculates the medians and ranges. [The testing guide](../../TESTING.md#development-checks-after-020) also covers the reverted experiment. The [recorded variables](queue.tsv), [pinned inputs](../9acl/README.md) and [queue selection instructions](../../TESTING.md#queue-selection) document how to reproduce the measurement. Store any new evidence separately.

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
