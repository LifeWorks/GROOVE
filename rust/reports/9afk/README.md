# Site queries and encounter costs at 8fb33ad5

PBS [376983](376983.log.txt) measured an exported [profile build](https://github.com/LifeWorks/GROOVE/commit/38ace66e943bda617cfffafea1e2c9a3fea0a967) with the solver from [8fb33ad5](https://github.com/LifeWorks/GROOVE/commit/8fb33ad5874a210c585d7078c44b7a10a8f364d9). This diagnostic records batch timings on core 0 of [n049](376983.hardware.txt). The [three fixed workloads](../9afj/README.md) reproduced [all 42 original files](376983.agreement.tsv).

| Share of step time | Planar | Sphere | Catalyst |
|---|---:|---:|---:|
| Selection and motion | 41.60% | 28.97% | 24.73% |
| All grid operations | 29.53% | 41.15% | 27.82% |
| Neighbor probes within grid time, as a share of the step | 19.91% | 25.93% | 18.83% |
| Encounter probabilities | Separate point path | 12.71% | 31.28% |
| Scaled functions within probabilities | — | 3.08% | 8.28% |
| Density, association and saving within probabilities | — | 4.45% | 13.68% |

The [phase table](376983.profile.tsv) contains nested measurements. Probes count toward grid time, and both candidate generation and overlap sweeps use the grid. In the catalyst run, candidate generation alone used 32.58% of each step. Its ordering pass used 5.53% of each step. Use uninstrumented release builds for speed comparisons.

```bash
diff -u rust/reports/9adr/376254.agreement.tsv <(cut -f1,3,4 rust/reports/9afk/376983.agreement.tsv)
(cd rust/reports/9afk && sha256sum --check --strict logs.sha256)
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
