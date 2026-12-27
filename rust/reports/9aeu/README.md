# Catalyst performance against the prior solver, Rust 0.2.0 and upstream NERDSS

**The catalyst median fell from 7.9885 to 6.1536 seconds, a 22.97% reduction from the start of this round.** The sphere took 8.78% less time. The planar median increased 0.57% and its ranges overlap. On the catalyst the development solver still took 1.867 times as long as optimized upstream C++.

## Single-core timings

PBS [376516](376516.log.txt) ran four programs on CPU 0 of [n098, AMD EPYC 9654](376516.hardware.txt). Cells show median elapsed seconds with the measured minimum and maximum in parentheses. Each change compares the new solver directly with the indicated baseline. A negative change is a reduction in time. The last column divides new elapsed time by C++ elapsed time.

| Model | Steps | Optimized C++ 1.4 | Rust v0.2.0 | Start 734566d3 | New dcbc1e3f | vs start | vs v0.2.0 | New / C++ |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| planar | 2,000 | 0.8434 (0.8426–0.8469) | 1.4725 (1.4713–1.4771) | 0.8144 (0.8123–0.8216) | 0.8190 (0.8159–0.8224) | +0.57% | −44.38% | 0.971× |
| sphere | 1,000 | 0.6655 (0.6640–0.6668) | 1.0214 (1.0185–1.0267) | 0.8003 (0.7964–0.8012) | 0.7300 (0.7282–0.7310) | −8.78% | −28.53% | 1.097× |
| catalyst | 12,000 | 3.2960 (3.2854–3.3003) | 11.0725 (11.0649–11.0998) | 7.9885 (7.9853–7.9984) | 6.1536 (6.1443–7.1348) | −22.97% | −44.42% | 1.867× |

The first measured catalyst block for the new solver took 7.1348 seconds elapsed and 6.1147 seconds of process CPU time. The other three elapsed times were 6.1443–6.1583 seconds. The [records](376516.cpu.tsv) do not determine the cause of the gap. We kept every measured observation, including that first run, in the [summary](376516.summary.tsv). All four catalyst runs finished sooner than the fastest starting run. These short measurements describe the three fixed workloads on this allocation.

## Measurement and accuracy

* The [upstream executable](../9acl/README.md) at `64827a11` was compiled with GCC 11.5.0 and `-O3 -ffp-contract=off`. Rust 1.100.0 built [v0.2.0](../../releases/v0.2.0.md), [734566d3](https://github.com/LifeWorks/GROOVE/commit/734566d319de80daf72be61a80099e79661b5ad7) and [dcbc1e3f](https://github.com/LifeWorks/GROOVE/commit/dcbc1e3f59550130d8e1c85190c8021e0f190085) at release level 3. All Rust builds used `--nerdss-1.4`. The [four program digests and nine input digests](376516.input-hashes.tsv) match the original [C++ and release builds](../9adz/README.md), [preceding solver](../9ael/README.md) and [new functional checks](../9aet/README.md).
* The [driver](../../tools/upstream_cases/cpu_review.py) used seed 20260810, the original input parameters and the original output schedule. Each model had one warmup per program and four timed blocks. Every program ran once in each launch position. The 60 processes include 12 warmups. Times include launch, initialization, simulation, ordinary output and shutdown. Preparation and comparisons are outside the timer.
* All [630 Rust file comparisons](376516.agreement.tsv) matched the [frozen manifest](../9adr/376254.agreement.tsv), including trajectory and native restart. Each engine reproduced its own earlier count and final coordinate digests. All 15 upstream runs retained a duplicate scheduled endpoint and verified its content. Cross-language random trajectories can differ. [Separate controls](../9aet/README.md) check file compatibility, conservation and equilibrium.

## Change history

The [initial profile](../9aem/README.md) identified comparable costs in candidate generation and probability evaluation. The six paired tests cover [site filtering](../9aen/README.md), [continuing encounters](../9aeo/README.md), [selection](../9aep/README.md), [monomer motion](../9aeq/README.md), [dense ordering](../9aer/README.md) and [single-site ordering](../9aes/README.md). Each used two alternating release builds. Their percentages describe separate allocations. The table above measures the combined changes in one job.

## Recheck

Run `python3 -B rust/reports/9aeu/check.py` from the repository root. It reconciles the six consecutive pairs of binary digests, job receipts, program and model identities, launch order, all output comparisons and the timing statistics. Use the [recorded variables](queue.tsv), [pinned inputs](../9acl/README.md) and [current queue conditions](../../TESTING.md#queue-selection) for a fresh run. Keep any new job evidence separate.

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
