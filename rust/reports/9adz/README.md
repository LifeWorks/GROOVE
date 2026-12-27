# 0.2.0 CPU comparison with corrected timing

**PBS 376277** ran four pinned executables in isolation, one at a time on CPU 0 of [n049, AMD EPYC 7662](376277.hardware.txt). The 0.2.0 executable from [eccdb633](../9adw/README.md) is the serial executable in [both packages](../9adx/README.md). The upstream solver is the [1.4 build](../9acl/README.md) from 64827a11. GCC 11.5.0 used `-O3 -ffp-contract=off`. Rust 1.100.0 used release optimization level 3. The new timing driver at 96f2ac27 changed no solver source.

## Observed elapsed time

The table gives medians in seconds for three measured blocks after one warmup. Each process includes launch, initialization, simulation, normal output and shutdown. Setup of the input files is outside the clock. A smaller time is faster.

| Model | Updates | Upstream 1.4 | Rust 0.1.0 | 1.4 pilot | Rust 0.2.0 | 0.2.0 / upstream time |
|---|---:|---:|---:|---:|---:|---:|
| rev_2D | 2,000 | 1.2054 | 2.5848 | 2.6079 | 1.9780 | 1.641× |
| gagsphere | 1,000 | 0.8381 | 4.0437 | 1.2949 | 1.3142 | 1.568× |
| bimol_state_change_rates | 12,000 | 4.6031 | Unsupported | 15.2657 | 14.4948 | 3.149× |

Compared with Rust 0.1.0 using its original options, 0.2.0 with `--nerdss-1.4` took 23.47% less time for the planar workload and 67.50% less for the sphere. The new profile changes some scientific conventions, so these are comparisons between supported modes. The centered catalyst requires 0.2.0 (#603).

Compared with the [pre-optimization 1.4 Rust build](../9adp/README.md) at 54e402c1, the candidate used 24.15% less time on the planar input and 5.05% less on the catalyst. The sphere median was 1.49% slower, with overlapping measured ranges. All three workloads took longer than optimized upstream C++ on this host. The largest gap is the catalyst. These short serial workloads cannot predict arbitrary production workloads or MPI scaling.

## Controls

* Same input bytes and seed 20260810 for every engine on a given workload. See [the pilot protocol](../9adp/README.md). Only the iteration count and output intervals were changed for timing. Each physical model kept its upstream parameters.
* [All 44 runs](376277.cpu.tsv) record wall nanoseconds, user and system microseconds and the unmodified count and final coordinate digests. The three primary programs rotate each measured block. The additional 1.4 pilot runs next to the candidate and alternates which goes first. Each supported pair preserves its earlier outputs. Independent engines can follow different stochastic histories.
* [#635](https://github.com/LifeWorks/GROOVE/issues/635) corrects up to one interval of 50 ms added by Python's timeout polling. The old [376274 data](../9ady/README.md) remain separate. The new driver uses blocking process completion with an independent 180 s alarm and measures child CPU time separately. The [input and program digests](376277.input-hashes.tsv) match 376274 and the earlier pilot in 376250. See [medians and ranges](376277.summary.tsv).

Run `python3 -B rust/reports/9adz/check.py` offline to verify the files, timing summaries and order. For a new measurement use the timing driver revision below. The exact-byte replay requires both previous directories. If they have expired, rebuild the [pilot](../9adp/README.md) and [candidate](../9ady/queue.tsv) from their original revisions in PBS, then substitute their job IDs. Use the newly recorded digests and keep this archive unchanged.

## Recheck

Choose a currently available queue according to [the PBS policy](../../pbs/README.md). Use the [pinned reference builds](../9acl/README.md) or rebuild them if the cluster has retired those work directories. Use the new job IDs in place of the original three when applicable. Run from a clean checkout of the tested revision with the referenced upstream objects present.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=96f2ac27b4bcc26e44c8689d4d50dcba60eceb4b,CASE=cpu_review,SERIAL=376070,LEGACY=376072,MPI=376071,MEASURE=1,REPLAY=376274,PILOT=376250 rust/pbs/upstream_cases.pbs
(cd rust/reports/9adz && sha256sum -c logs.sha256)
```

See the [submissions](queue.tsv), [queue samples](scheduling/decisions.tsv), [PBS accounting](receipts.tsv) and [successful transcript](376277.log.txt). Logs omit trailing whitespace. The [case driver](../../tools/upstream_cases/cpu_review.py) writes individual commands, outputs and diagnostics under each job directory.
