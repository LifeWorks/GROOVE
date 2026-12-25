# Several soluble rigid removal rules

At `d37cb23`, each distinct sink type has its own free monomer
order, state filter, probability and observation label. A source can
target one of these types or a different type. The solver keeps its
existing single-source limit and the earlier single-sink event columns.

* [338997](338997.log.txt) and [339005](339005.log.txt) exposed
  [#306](https://github.com/LifeWorks/GROOVE/issues/306). The new test
  initialized one shared counter three times. The first declaration
  sets its initial value once. At `2c3ab1b`, [339113](339113.log.txt)
  passed all 23 population tests. [339013](339013.log.txt) passed
  the 12 regional controls at the earlier revision.
* [339114](339114.log.txt) and [339115](339115.log.txt) exposed
  [#307](https://github.com/LifeWorks/GROOVE/issues/307). Two ranks
  could list the same sinks in different orders. At `2bdeb9e`,
  `nerdss-data` checks both position and site count by type.
  [339250](339250.log.txt) passed 794 serial tests and
  [339264](339264.log.txt) passed 685 functional tests. The groups overlap.
* At `2c3ab1b`, [339117](339117.log.txt) reproduced the
  [432 intervals](combined.tsv) and [960 component records](combined_components.tsv)
  from [9jr](../9jr/README.md) byte for byte. [339118](339118.log.txt)
  read its saved cuts and repeated 216 continuations, 504 component
  comparisons and 1,512 output comparisons. The [summary](summary.tsv)
  matches the earlier one.

Use the [submissions](queue.tsv) and [receipts](receipts.tsv) for
exact revisions. Compare the three tables with
`for f in combined combined_components summary; do cmp rust/reports/9jy/$f.tsv rust/reports/9jr/$f.tsv; done`.
See [9jz](../9jz/README.md) for serial exchange and
[9ka](../9ka/protocol.md) for independent MPI decisions.
