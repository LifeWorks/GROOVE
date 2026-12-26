# Verification of the delivery archive

On 2026-12-26 the GitHub branch `rust-rewrite` and local HEAD both
identified [b977f364e3c2c9f53ce79b8830517ce871f90899](https://github.com/LifeWorks/GROOVE/commit/b977f364e3c2c9f53ce79b8830517ce871f90899).
That commit stores the acceptance report and the first full readback
after posting [all five stages of #101](https://github.com/LifeWorks/GROOVE/issues/101#issuecomment-8089804530).
The report is a separate commit from the tested solver
`7a1c86ea24b90a72f7442249af3c839e76d18c6e`.

[The production trees](production.tsv) match the frozen candidate.
The build manifests, lockfiles and MPI build script also matched.
The [local review](archive.log.txt) checked the original 96 inputs, 21
test selections, 594 submissions, 359 stage assignments, 33 raw tables,
Git evidence paths and local links in 24 documents. Its last three units
were W16, contingent on this very upload and readback. They were
credited only after verifying the remote commit. No simulation was added.

The [GitHub CLI readback](github.log.txt) independently checked 571 issue
states and 560 sets of labels and comments. Four local tests cover
interruption between posting a resolution and confirming a closure. The
open #101 in that snapshot is the administrative handoff. The five
technical checks are recorded in the thread. This snapshot is retained
even if the tracker subsequently closes. Use the [latest ledger](../../ISSUE_RESOLUTION_AUDIT.md)
to check current status. No other project jobs or pending PBS edits
were included in the handoff.

From the repository root, compare the two archived commits directly.

```bash
candidate=7a1c86ea24b90a72f7442249af3c839e76d18c6e
report=b977f364e3c2c9f53ce79b8830517ce871f90899
git merge-base --is-ancestor "$report" origin/rust-rewrite
git diff --exit-code "$candidate" "$report" -- Cargo.toml Cargo.lock rust/Cargo.toml rust/src rust/rayon/src rust/mpi/src rust/mpi/build.rs rust/hybrid/src rust/mpi/Cargo.toml rust/mpi/Cargo.lock rust/rayon/Cargo.toml rust/rayon/Cargo.lock rust/hybrid/Cargo.toml rust/hybrid/Cargo.lock
for path in rust/src rust/mpi/src rust/rayon/src rust/hybrid/src
do
    git rev-parse "$candidate:$path" "$report:$path"
done
```

For the current read-only checks see [the verification guide](../../TESTING.md#frozen-7a1c86ea-candidate)
and [GitHub readback procedure](../9abu/README.md).
