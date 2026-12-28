# Single-core comparison after the assembly changes

**Catalyst time fell from 8.0888 to 6.5440 seconds, a 19.10% reduction from the previous development build.** This is 54.80% less time than the published Rust solver. The catalyst still takes 1.425 times as long as optimized upstream C++ on this core. Sphere elapsed time fell by 16.19% from the previous development build. All four sphere runs finished sooner than the fastest C++ run. The planar median decreased 0.73% from the previous development build, with slightly overlapping ranges.

## Single-core timings

PBS [376869](376869.log.txt) used core 0 of [n046, AMD EPYC 7662](376869.hardware.txt) for four optimized programs. The [five-queue comparison](scheduling/decisions.tsv) counts only idle hosts eligible for timing. The selected node had all 128 cores available at submission. The [allocation](scheduling/allocations.tsv) requested eight cores for building and ran each simulation on one core. This is a measurement on one CPU model, with the original three fixed workloads.

| Model | Steps | Optimized C++ 1.4 | Rust v0.2.0 | Start d9d617fb | New e77683dd | vs start | vs v0.2.0 | New / C++ |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| planar | 2,000 | 1.1364 (1.1351–1.1400) | 1.9789 (1.9763–1.9827) | 1.1103 (1.1073–1.1168) | 1.1021 (1.1001–1.1075) | −0.73% | −44.31% | 0.970× |
| sphere | 1,000 | 0.8345 (0.8337–0.8358) | 1.3080 (1.3071–1.3119) | 0.9541 (0.9531–0.9577) | 0.7997 (0.7992–0.8003) | −16.19% | −38.86% | 0.958× |
| catalyst | 12,000 | 4.5909 (4.5857–4.5972) | 14.4768 (14.4702–14.4885) | 8.0888 (8.0837–8.0905) | 6.5440 (6.5426–6.5499) | −19.10% | −54.80% | 1.425× |

Each cell shows the median elapsed seconds and the range over four timed launches. A negative percentage means a shorter run. The final column divides the new Rust median by the C++ median. The [measurements](376869.cpu.tsv) and [summary](376869.summary.tsv) retain all timed observations. Each program also ran one warmup per model.

## Measurement and accuracy

* The [upstream executable](../9acl/README.md) at `64827a11` was compiled with GCC 11.5.0 and `-O3 -ffp-contract=off`. Rust 1.100.0 built [v0.2.0](../../releases/v0.2.0.md), [d9d617fb](https://github.com/LifeWorks/GROOVE/commit/d9d617fb8c992ce424a3c7ce5719beea11ce0128) and [e77683dd](https://github.com/LifeWorks/GROOVE/commit/e77683dd06d4b61d26679fd2dbddddfe0cada682) with release optimization level 3. The Rust programs used `--nerdss-1.4`. The [four program digests and nine inputs](376869.input-hashes.tsv) match the [C++ and release builds](../9adz/README.md), [preceding development solver](../9aeu/README.md) and [functional checks](../9afi/README.md).
* The [driver](../../tools/upstream_cases/cpu_review.py) used seed 20260810 with the original model parameters and output schedules. Each program ran once in each launch position. There were 60 processes including 12 warmups. Elapsed time covers launch, initialization, simulation, ordinary output and shutdown. Preparation and comparisons are outside the timer.
* All [630 Rust file comparisons](376869.agreement.tsv) match the [42 reference digests](../9adr/376254.agreement.tsv), including trajectory and native restart. Each engine reproduced its own earlier count and final coordinate digests. All 15 upstream runs retained and verified the duplicate scheduled endpoint. Cross-language random trajectories can differ. [Separate controls](../9afi/README.md) cover file compatibility, conservation and equilibrium.

## Retained changes

The [starting profile](../9aew/README.md) identified candidate generation, probability evaluation and motion as the largest costs. Seven retained changes cover [unconditional rates](../9aey/README.md), [continuing catalyst contacts](../9aez/README.md), [dilute overlap sweeps](../9afa/README.md), [initial and ordinary bulk contacts](../9afb/README.md), [spherical reflection and membership](../9afc/README.md), [visit reuse](../9afd/README.md) and [rotation by site radius](../9afe/README.md). The [compact grid](../9aex/README.md) and [terminal role index](../9aff/README.md) did not improve the elapsed medians and were excluded. The solver binary from the last retained comparison matches e77683dd, which includes a further test of visit order.

The paired results came from different allocations. Use the direct comparison above for the combined effect.

## Recheck

Run `python3 -B rust/reports/9afj/check.py` from the repository root. It reconciles the chain of seven comparisons with the final binary, verifies job records, checks launch order and outputs, and recalculates each median and range. For a new PBS measurement use [these variables](queue.tsv), [pinned inputs](../9acl/README.md) and [current queue conditions](../../TESTING.md#queue-selection). Keep fresh evidence separate.

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
