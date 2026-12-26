# Standalone reader acceptance for the current serial layout

[366134](366134.log.txt) on `31423e7b` passed all six
[standalone tests](../../tests/standalone.rs) and clippy for the
library, binaries and the standalone and surface addition targets.
This reran just the affected checks after using fixed groups of six
TX1 fields with two directions of three. [Options](queue.tsv) and
[receipt](receipts.tsv) retain the revision and queue.

For [#457](https://github.com/LifeWorks/GROOVE/issues/457) retain
the [paired C++ comparison](../9wm/README.md), [paused surface](../9wt/README.md)
and the [inventory](../9wu/README.md). A model reconstructed from
the archive is a new base for later native restarts. Preserve that file,
the generator for the original cut and any subsequent edit files.
A legacy transfer lacking TX1 data, missing history, an external carrier
count table or an earlier marked schedule still needs its source evidence.
