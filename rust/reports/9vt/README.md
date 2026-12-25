# One-way contacts followed by free recovery

Solver `5137d8e6` corrects #448. After a one-way conversion, retain
its positive survival for the next serial step if a free transition
can return the changed site to that same input. This does not
enable a new reaction or change a coordinate. A transition to a
third state does not qualify. The encounter expires after the next
scan if no new encounter occurs. Rate edits without a physical
step keep the applicable prior survival. The independent owner
solver permits one state conversion per participant in a step.
When importing a serial origin it validates and discards the
encounter if only a second conversion could reuse it.

The [test](../../tests/gui_pairs.rs) covers both target states,
a rate interruption, native, PC1 and unmarked text continuations.
[364104](364104.log.txt) passed 959 tests and [364108](364108.log.txt)
passed 838. See [launches](queue.tsv), [receipts](receipts.tsv),
[original returns](../9vu/README.md) and [owners](../9vv/README.md).
