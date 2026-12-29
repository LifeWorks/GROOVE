# Reader and discovery validation

[Scheduler history](receipts.tsv)

- [378348](378348.log.txt) failed during the archive check because
  `tests/inventory.rs` includes `examples/inventory.rs`. This repeats
  [#653](https://github.com/LifeWorks/GROOVE/issues/653) in the new
  driver. No model or analysis test ran in this attempt.
- [378349](378349.log.txt) passed on n048 at `a8e5e736` after exporting
  the examples. All 59 reader checks and 3 command checks passed.
  [The five new tests](../../../tests/data/ensemble.rs) cover directory
  depths and duplicate names, escaped CSV/JSON, independent observations
  versus summed ranks, rejection of duplicate files and inconsistent grids,
  and nonzero sample dispersion for neighboring large counts.

Run `rust/pbs/io05.pbs` with `STAGE=readers` and `REVISION` set to the
tested commit. The driver uses a clean commit export in the PBS directory.
The next step verifies Python selection, arrays and returned data frames.
