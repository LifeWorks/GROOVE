# Recheck a loop at the moment of association

[PR 28](https://github.com/JohnsonBiophysicsLab/NERDSS/commit/e9a7df24) admits an in-place bond only when the interfaces are still within the same-component limit. In fixed bulk systems a different member of a rigid group can react in the same step. An encounter first listed under diffusive reach can then refer to members of a single component. The old binding code checked membership but skipped the new distance test.

[376216](376216.log.txt) on `349267e5` confirmed the defect with two dimers from the existing hexamer model. Their free outer sites had a pending diffusive visit. Adding a bridge between the middle particles left all three real bonds at 1 nm. The outer sites were 3 nm apart. The old code recorded a fourth bond despite a 1.2 nm cutoff.

[376217](376217.log.txt) on `47b3eac5` checked the same pending visit against the committed pose. The strict inequality also rejects equality. Contact state changes retain their own branch. Both admission and commitment use the same loop metric, with a projected distance for flat surface pairs, an arc for optimized spherical surface pairs and an ordinary separation for bulk sites.

| Separation (nm) | Number of bonds | Extra log records | Result |
|---|---:|---:|---|
| 3.0 | 3 | 0 | Refused, unchanged snapshot |
| 1.2 | 3 | 0 | Refused, unchanged snapshot |
| 1.1 | 4 | 1 | Accepted, all four members stationary |

All three outcomes retained one component. Nine unit tests, 21 assembly tests and four bond event tests passed, including closure and release. Clippy passed. The opt-in original population replay was skipped. The separate cluster threshold and paired-site review continue under [#627](https://github.com/LifeWorks/GROOVE/issues/627).

## Recheck

Choose a currently available queue according to [the PBS policy](../../pbs/README.md). Use the [pinned reference builds](../9acl/README.md) or rebuild them if the cluster has retired those work directories. Use the new job IDs in place of the original three when applicable. Run from a clean checkout of the tested revision with the referenced upstream objects present.

```bash
mkdir -p target/pbs-logs
qsub -o target/pbs-logs/ -q "$QUEUE" -v REVISION=47b3eac5d0070773b1ab8f840726fcb2e84f5b00,CASE=closures,SERIAL=376070,LEGACY=376072,MPI=376071 rust/pbs/upstream_cases.pbs
(cd rust/reports/9adj && sha256sum -c logs.sha256)
```

See the [submissions](queue.tsv), [queue samples](scheduling/decisions.tsv), [PBS accounting](receipts.tsv) and [successful transcript](376217.log.txt). Logs omit trailing whitespace. The [PBS driver](../../pbs/upstream_cases.pbs) runs the focused Rust checks from the recorded Git revision. The main assertion is in [the test source](../../src/assembly.rs).
