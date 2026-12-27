# One-core comparison of optimized Rust, 0.2.0 and upstream NERDSS 1.4

The optimized solver spent **44.30% less elapsed time on the planar input, 22.33% less on the sphere and 28.13% less on the catalyst** than Rust 0.2.0 in PBS [376469](376469.log.txt). The catalyst still took 2.419 times as long as optimized upstream C++.

## Timings

Each entry shows the median in seconds, followed by the measured range. Change is 100 × (development / release − 1). The last column is elapsed time relative to C++. All values in a row come from the same core in the same allocation.

| Workload | Updates | Upstream 1.4 | Rust 0.2.0 | Development | Change | Development / C++ |
|---|---:|---:|---:|---:|---:|---:|
| rev_2D | 2,000 | 0.8444 (0.8394–0.8472) | 1.4687 (1.4680–1.4771) | 0.8180 (0.8128–0.8247) | −44.30% | 0.969× |
| gagsphere | 1,000 | 0.6648 (0.6641–0.6792) | 1.0247 (1.0244–1.0250) | 0.7959 (0.7942–0.8037) | −22.33% | 1.197× |
| bimol_state_change_rates | 12,000 | 3.2940 (3.2906–3.2947) | 11.0876 (11.0626–11.1077) | 7.9685 (7.9672–7.9802) | −28.13% | 2.419× |

On this machine the planar median was 3.12% below the C++ time. The small difference should be interpreted locally. The sphere took 19.71% longer than C++ and the catalyst took 141.91% longer. These short single-core runs describe only the three fixed inputs. They cannot establish throughput on other machines, in MPI jobs or on a GPU.

## Method and controls

* PBS used CPU 0 of [n100, AMD EPYC 9654](376469.hardware.txt). Upstream [64827a11](../9acl/README.md) used GCC 11.5.0 with `-O3 -ffp-contract=off`. Rust 1.100.0 built [v0.2.0](../../releases/v0.2.0.md) and the [verified development solver](../9aek/README.md) at release optimization level 3. Both used `--nerdss-1.4`. The [three executable digests and nine input digests](376469.input-hashes.tsv) match the respective reference builds and model files.
* The [driver](../../tools/upstream_cases/cpu_review.py) used seed 20260810, unchanged model parameters and the same update counts and output schedules as [376277](../9adz/README.md). Each model ran one warmup per program and three measured blocks with the starting program rotated. The [36 process records](376469.cpu.tsv) include elapsed and CPU times. The [summary](376469.summary.tsv) excludes warmups. Timing includes launch, initialization, simulation, normal writes and shutdown. Preparation and file comparisons occur outside the timer.
* Every Rust run matched all 14 files for its input in the [frozen manifest](../9adr/376254.agreement.tsv), including the trajectory and native restart. That gives [336 successful file comparisons](376469.agreement.tsv) across two Rust builds, four runs and three models. Each program also reproduced its own earlier count and final-coordinate digests. C++ emitted a duplicate scheduled endpoint in all 12 runs. Each duplicate was checked and retained. Cross-language random trajectories can differ. The [functional controls](../9aek/README.md) check conservation and equilibrium separately.

## Retained changes

Six comparisons guided the implementation. They cover [assembly and ordering](../9aeb/README.md), [centered motion and encounter history](../9aec/README.md), [complementary sites](../9aed/README.md), [free points](../9aee/README.md), [paired function evaluations](../9aef/README.md) and [particle staging and dimer translation](../9aei/README.md). These measurements used different hosts. The table above measures the combined result directly. An [extra rate cache](../9aej/README.md) saved 1.42% on the catalyst while adding 2.00% on the planar input in its paired job. The development solver excludes that experiment.

## Recheck

Run `python3 -B rust/reports/9ael/check.py` from the repository root. It verifies the queue record, Git revisions, executable and input digests, output digests, run order and summary against the archived measurements. For a fresh measurement use the [recorded request](queue.tsv), a [current queue](../../TESTING.md#queue-selection) and the [pinned upstream builds](../9acl/README.md). If the original work directories have expired, rebuild those references and substitute their verified job IDs. Preserve this comparison as the original measurement.

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
