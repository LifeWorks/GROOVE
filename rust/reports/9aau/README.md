# Replay of option grids and original checkpoints

[370829](370829.log.txt) ran the [checks](../../pbs/option_replay.py) with
solver `c37cbbea` and driver `b612c96d`. See [checks.tsv](checks.tsv),
[options.tsv](options.tsv) and [saved output](replay.zip).

* Seven complete C++ option controls from [370629](../9aaq/README.md)
  and [370679](../9aar/README.md) match the five periods, the filenames
  and periods of all 70 intermediate saves, initial and final coordinates,
  and final random streams. Each numbered stream provided by C++ matches.
  The matrices include width 4 and the unqualified original width 500.
  Disabled matrices retain the two empty section headings in C++ export.
* The eighth input, the sphere, matches the initial C++ coordinates. Both
  Rust spellings have radius 25, the same tables, ten saves, final coordinates
  and random stream. There is no completed sphere reference in 370629.
* Four [point joins](../9aas/README.md) from [370799](../9aat/README.md)
  also match the original time series. Both the original and the exported
  serial first cut resume to the same final coordinates and GSL state for each
  case. All 72 subsequent rejection and success records match.

`identical+repeat` means the entire C++ file is the Rust file followed by
one exact copy of its final record, full XYZ frame or full matrix section
([#8](https://github.com/LifeWorks/GROOVE/issues/8)). The comparison keeps
the original file unchanged and rejects any other extra data. See the
[submission ledger](queue.tsv) for all four immutable source jobs.
