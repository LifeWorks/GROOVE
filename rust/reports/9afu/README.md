# Phase costs after six retained CPU changes

PBS [377032](377032.log.txt) profiled an exported snapshot of [ae3d02c6](https://github.com/LifeWorks/GROOVE/commit/ae3d02c61abe9f49c3e223c0482c0af6bbbce371) on core 0 of [n049](377032.hardware.txt). The measurements use the same fixed inputs and core as the [starting profile](../9afk/README.md). The [42 output hashes](377032.agreement.tsv) agree with that run. Timed release comparisons run without these clocks.

| Catalyst phase | 376983, s | 377032, s | New share of step time |
|---|---:|---:|---:|
| Candidate generation | 2.178 | 1.702 | 33.46% |
| Probability calculation | 2.091 | 1.667 | 32.78% |
| Selection and motion | 1.653 | 1.021 | 20.07% |
| Sweep | 0.527 | 0.474 | 9.31% |
| All steps | 6.684 | 5.087 | 100% |

The [phase table](377032.profile.tsv) includes nested intervals. Of the 25,165 site searches, 12,000 used the compact query. Its intersections, final distance and acceptance checks took 0.707 s. The ordinary cell search handled 13,165 queries. Collecting points and roles took 0.255 s across both paths. Ordering candidates took 0.370 s. The probability pass still spends 0.557 s on the scaled functions and 0.629 s finishing and saving the encounters.

The sphere profile spent 42.07% of each step on site searches and 8.20% on collecting points alone. Planar grid work took 29.40% of step time. Try merging the order and neighbor passes and constructing role masks alongside the site list. Check each change against the three release workloads.

```bash
cd rust/reports/9afu
sha256sum --check --strict logs.sha256
cmp 377032.agreement.tsv ../9afk/376983.agreement.tsv
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
