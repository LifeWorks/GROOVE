# Rate changes with a selected mixed population

[336387](336387.log.txt) checked the three competing templates on
`1d80ef3`. Each of A, B and C is selected in turn in a box and sphere
with unconditional removal or a state-specific sink. The selected
template has three, four or five sites. Both other templates retain
their original IDs. The [protocol](protocol.md) covers four changes
to the two competing channels and population rules. Runs include
immediate saves, two edits at one step, and changes of rank layout.

* [216 segments](combined.tsv) and [480 checkpoints](combined_components.tsv)
  passed. All twelve [stopped runs](summary.tsv) retained exactly
  the two fixed partners. Reopened runs ended with 16 or 17 members.
  For A, the second pair of immediate edits discarded two prior
  contact histories without moving a particle. B and C had none to discard.
* [336388](336388.log.txt) reproduced the [108 single-template
  segments](control.tsv) and [240 checkpoint records](control_components.tsv)
  from [9ix](../9ix/README.md) byte for byte.
* [336390](review/336390.log.txt) failed before the first MPI replay
  due to label and template assignment in the checker (#301).
  [336458](review/336458.log.txt) used `646ec23` and the same solver
  to reload the step-7 cuts before and after the edits and step 9.
  All 36 [saved cuts](cuts.zip) passed at one and four MPI ranks and
  at two ranks with two workers each. The 108 continuations match
  252 component digests and 756 output digests.

Use `python3 -B rust/reports/9jp/check.py | diff -u rust/reports/9jp/summary.tsv -`.
The live [producer arguments](queue.tsv) and [replay arguments](review/queue.tsv)
select the same solver. Use the corrected driver for an independent
replay. Retain [both](review/receipts.tsv) replay receipts and the
[two producer receipts](receipts.tsv). Independent source and sink
templates remain a separate test.
