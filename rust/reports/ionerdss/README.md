# Reference checks for ioNERDSS 2.2.5

[Scope and commands](../../IONERDSS.md) · [Scheduler receipts](receipts.tsv) · [Comparison results](comparison.tsv) · [Paired CSV files](comparison/)

Two existing inputs ran with unmodified GROOVE v0.4.1. Each Rust and
Python calculation used the same files. No simulation result was edited.
The analysis branch changes only the reader, documentation and checks.

| PBS job | Input or revision | Result |
|---|---|---|
| [377787](377787.log.txt) | [Python dependencies](reference.txt) | Imported the 2.2.5 analyzer, data loader and transition routines with Python 3.12.8 in a private job directory |
| [377792](377792.log.txt) | [Single-type](../../tests/fixtures/sites/replay) seed 123 and [two-type](../../tests/fixtures/gui/bind.inp) seed 207 | Saved [six file digests](377792.files.sha256) and reproduced the multi-type difference in [#652](https://github.com/LifeWorks/GROOVE/issues/652) |
| [377795](377795.log.txt) | [1d6f639b](https://github.com/LifeWorks/GROOVE/commit/1d6f639b48cd82c564d59ee974f98bf16183eeb4) | Exit 1 before tests. The source export lacked `rust/examples/inventory.rs`, which the inventory tests import |
| [377796](377796.log.txt) | [254654a1](https://github.com/LifeWorks/GROOVE/commit/254654a1a21aad5ecf0c87bd8829f6b6a184ef18) | Export fixed for [#653](https://github.com/LifeWorks/GROOVE/issues/653). Formatting, Clippy, 52 data and 3 command tests passed |
| [377798](377798.log.txt) | [8162ba42](https://github.com/LifeWorks/GROOVE/commit/8162ba42bb7e9bc662f3c4790b346288d9d6dd80) | Formatting, Clippy, 54 data and 3 command tests passed. All 17 table comparisons passed |
| [377799](377799.log.txt) | [2562af7e](https://github.com/LifeWorks/GROOVE/commit/2562af7efccec5d5a0d782b58308419f842b96e6) | The Python launcher and the published `groove` agreed with a direct seed 1 run. The [optimized reader](377799.results.sha256) agreed with `Analyzer` |

## What was compared

The [reference script](../../tools/ionerdss_reference.py) checks the package
tree and input digests. It compares names, times, counts, individual
lifetimes, matrix cells and size indices exactly. For probabilities, free
energy and mass-weighted means it requires matching undefined entries,
a relative tolerance of `1e-14` and zero absolute tolerance. All observed
finite differences were zero. The `nan` column counts undefined entries
in each output, including sizes never observed.

- Five tables use the single-type cumulative data, including the
  [last matrix](comparison/full-matrix.csv), [full summary](comparison/full.csv),
  [window matrix](comparison/window-matrix.csv), [window summary](comparison/window.csv)
  and [six lifetime observations](comparison/lifetimes.csv). The window
  includes 0.3 through 0.9 microseconds, kT of 2 and uncorrected event weights.
- Ten tables use the two inputs to check copy counts, the exact monomer
  composition, maximum and mass-weighted sizes, and include, exclude and
  counting filters. The two messages about no matching complexes in
  [377798](377798.log.txt) are expected when excluding the only type.
- The remaining two comparisons use the original labeled
  [A](comparison/type-A.csv) and [B](comparison/type-B.csv) blocks.
  The Python parser in 2.2.5 appends all numeric rows in a time block
  and produces one 32 by 16 array. That array is unsuitable for per-type
  probabilities. The reference script independently extracts each 16 by
  16 block from the raw file for these two cases. The `.python.csv` suffix
  identifies the comparison side, including these two direct extractions.
  [Reader tests](../../tests/data/ionerdss.rs) also use unequal widths,
  nonzero entries and reversed lifetime labels. The external package is unchanged.

## Optional Python launch

[377799](377799.log.txt) used [the same replay model](../../tests/fixtures/sites/replay)
with the launcher's default settings. The final native checkpoint, transition,
histogram and copy-number files matched an explicit direct seed 1 run byte
for byte. Both readers returned 20 size rows, no completed lifetimes and
five histogram frames. The independent seed 123 reference in 377798
covers nonempty lifetimes. See [the launch script](../../examples/ionerdss_workflow.py)
and [seed handling](../../IONERDSS.md#use-the-python-launcher-with-groove).

## Reproduce

Start with [the two input decks and reference setup](../../TESTING.md#ionerdss-analysis).
The [PBS script](../../pbs/ionerdss.pbs) writes results under
`target/pbs/<job-id>/`. Its `comparison/` directory contains both sides
of each table and `comparison.tsv`. Original job directories include
the unabridged installation log and simulation outputs. The logs here
replace local paths with placeholders.
