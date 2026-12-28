# Site history build failure in the legacy assembly reader

PBS [377023](377023.log.txt) attempted to compare [4b6b666c](https://github.com/LifeWorks/GROOVE/commit/4b6b666c2a5bdadbb83bb5ba68b269283fc159a4) with [fb691da3](https://github.com/LifeWorks/GROOVE/commit/fb691da3bbb58c49499af4f5e6dad98d89f9bba6). The compiler rejected a direct map assignment and the collection of remapped endpoints in `legacy_assembly.rs` (E0308 and E0277). It also warned about the range emptiness calls. The job exited 101 before tests or timing. There is no speed or correctness result for this revision.

[#639](https://github.com/LifeWorks/GROOVE/issues/639) tracks both legacy conversions. The follow-up uses the same baseline. The first failure remains in the trial count.

```bash
(cd rust/reports/9afr && sha256sum --check --strict logs.sha256)
```

See [requests](queue.tsv), [queue samples](scheduling/decisions.tsv), [receipts](receipts.tsv) and [hashes](logs.sha256). Logs omit trailing whitespace.
