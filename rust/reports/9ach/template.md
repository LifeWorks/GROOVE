# Historical mapping and current input checks

[Issue #577](https://github.com/LifeWorks/GROOVE/issues/577) is a test fixture
problem following [the template repair](../9acg/README.md). The loader refuses
a second mapping when a local file already exists. This precedes validation
of the rates in the input. The [previous CI run](https://github.com/LifeWorks/GROOVE/actions/runs/52080954137)
and [PBS 375882](375882.txt) both reached the old assertion in the coupled
tests. The job exited 101. No solver change was needed for this correction.

[Commit 0ea5f268](https://github.com/LifeWorks/GROOVE/commit/0ea5f2681a63e961d56a6bf6819f0e7b2ce4a9a2)
reconstructs both original parent layouts in a temporary directory. It
checks the missing file and the mapped rate error there, and checks the
identical direct rate error and duplicate mapping rejection in the repaired
checkout. The inventory test matches exactly the two affected historical
rows against their current results. The original inventory and numerical
references are unchanged. Both historical and current inventory fixtures
resolve to Git blob `06292f6351527a4ff22f71f686e7c468be099372`.

[375884](375884.txt) passed formatting, Clippy, the complete serial test
command and documentation with warnings denied. The test summaries cover
1,018 passes, zero failures and 59 previously designated ignored tests.
The extracts retain the target test names, results, totals and exit codes.
See the [queue](queue.tsv), [receipts](receipts.tsv) and
[GitHub verification](https://github.com/LifeWorks/GROOVE/actions/runs/52081585667).
The choice of a release rate for #530 remains open.

```sh
mkdir -p target/pbs-logs
qsub -q "$QUEUE" -o target/pbs-logs/ -v REVISION=0ea5f2681a63e961d56a6bf6819f0e7b2ce4a9a2 rust/pbs/serial_ci.pbs
```
