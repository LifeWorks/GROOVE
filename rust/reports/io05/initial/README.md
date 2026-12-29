# Initial integration run

[Commit fba9813b](https://github.com/LifeWorks/GROOVE/commit/fba9813b05b1031c20d067182660577451f7e97c)
· [Arguments](jobs.tsv) · [Receipts](receipts.tsv) · [Superseded artifact hashes](superseded.sha256)

This is the one integrated submission. Six jobs passed and one stopped
in the optional compile check. The files from its builders are retained
only as evidence. The correction changes files included in the source of
each archive, so all distributed artifacts must be rebuilt together.

| PBS | Result |
|---|---|
| [378429](378429.log.txt) and [378430](378430.log.txt) | Open MPI 5 and 4 installation, deterministic replay, rank outputs, reader checks and hybrid continuations passed. |
| [378431](378431.log.txt) | Offline parallel source compiled and produced matching serial, Rayon, rsmpi, direct and hybrid results. |
| [378432](378432.log.txt) | CPU archive installation and sample checks passed. |
| [378433](378433.log.txt) | Vendored extension source, wheel, full and bare environments, and an isolated notebook passed. |
| [378434](378434.log.txt) | Clean source, historical register, compilation, 31 [test summaries](tests.txt), rustdoc, local installation, step 17 to 39 continuation and table checks passed. The suite reported 1,111 passed, 0 failed and 63 ignored. |
| [378435](378435.log.txt) | Exit 101. Enabling the pre-existing candidate-search feature brought two definitions of the same public module into scope. [#677](https://github.com/LifeWorks/GROOVE/issues/677) tracks the regression. |

[Focused verification](../batch-api/README.md) covers the failed feature
and the interrupted current and historical program comparison. The
[original CI result](https://github.com/LifeWorks/GROOVE/actions/runs/52492729928)
covers the default build only. The source and output of every job remain in
`target/pbs/<job>.bcm11`. Portable copies use placeholders for local paths.
