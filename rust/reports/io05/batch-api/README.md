# Public batch APIs and command compatibility

[Original failure](../initial/378435.log.txt) · [#677](https://github.com/LifeWorks/GROOVE/issues/677)
· [Fix](https://github.com/LifeWorks/GROOVE/commit/0e86fd99dfa65f6c8f897e53a5e803dfd5373e8a)
· [Receipts](receipts.tsv)

The legacy optional spatial API and the new local replica controller both
occupied `nerdss_rs::batch`. The feature now re-exports its original five
items from the shared public module, retaining the original client import
paths. The [four-file delta](input-delta.txt) to fba9813b changes only
conditional re-exports, a feature-specific test and its PBS stage. With
the feature disabled neither conditional export participates in compilation.
No formulas, random draws, output data, checkpoints, MPI protocols,
reader logic or Python methods changed.

* [378436](378436.log.txt) at 0e86fd99 used `STAGE=batch-api` with
  [io05.pbs](../../../pbs/io05.pbs). It passed the feature check,
  13 workflow tests including simultaneous use of both interfaces, two
  CPU spatial controls and all 12 default workflow tests.
* [378437](378437.log.txt) at the same commit completed the
  [original command test](../../../pbs/groove_commands.pbs) through
  the formerly failing optional compile step. All three CLI tests passed.
  Each of the twelve [command versions](versions.tsv) reported 0.5.0.
  Every output directory matched the default command. All twelve
  [checkpoint digests](commands.tsv) agree.

The build check uses the existing optional dependency. This issue has
no effect on the separate future work in #102.
