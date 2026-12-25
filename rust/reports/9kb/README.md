# Ordered soluble rigid sources and per-template initialization

At `23a6354` sources can select multiple distinct soluble templates
in a box or sphere. The declared order fixes the sequence of serial
draws and the ID ranges. Native and RX1 recovery recognize the
original ID ranges and previously active source types. Each source
provides its own newborn states. The special two-source implicit
surface continues to use its earlier format.

For distributed runs a separate stream keyed by source position
keeps the single-source draw at position zero. The event record
carries every source's width and global count. Only local placements
contribute to the owner's signed counters. The merge follows newly
assigned IDs through intervening steps without trajectory frames.

* [340070](340070.log.txt) and [340101](340101.log.txt) passed 26
  population and 12 regional checks. [340078](340078.log.txt) and
  [340091](340091.log.txt) passed 798 serial and 689 functional tests,
  including ordered declarations, an inactive source, three sources
  and the sparse output test. Groups overlap.
* [340111](340111.log.txt) reproduced [432 intervals](combined.tsv)
  and [960 component records](combined_components.tsv) from
  [9ka](../9ka/README.md). [340118](340118.log.txt) reproduced the
  earlier [summary](summary.tsv) and all 216 continuations. Compare
  the three tables using
  `for f in combined combined_components summary; do cmp rust/reports/9ka/$f.tsv rust/reports/9kb/$f.tsv; done`.

See the [test protocol](protocol.md), [job list](queue.tsv),
[serial exchange](../9kc/README.md) and [MPI tests](../9kd/protocol.md).
