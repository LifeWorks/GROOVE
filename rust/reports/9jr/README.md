# Independent soluble source and sink

Solver `db82893` assigns one creation rule and one removal rule to
their respective templates. Reversing the declaration order preserves
the assignment. For distinct templates, the sink's state filter and
monomer order exclude births even if the two templates have the same
states. An RX1 import checks the initial counts of every fixed type,
the remaining original sink IDs and the type of each new ID.

* [336864](336864.log.txt) ran 20 tests including the six directed
  pairs in a box and sphere. The [serial](336865.log.txt),
  [regional](336866.log.txt) and [functional](336867.log.txt) groups
  passed 790, 12 and 681 tests respectively. These groups overlap.
* [336939](336939.log.txt) ran the [24 cases](summary.tsv) in the
  [protocol](protocol.md) with driver `171089b`. The [432 segments](combined.tsv)
  and [960 checkpoints](combined_components.tsv) include four rate
  changes. Both the initial and newly created source members persist.
  Only the original sink can retire. The reopened runs ended with 18
  or 19 members, depending on the case.
* [336947](336947.log.txt) reproduced the [216 segments](control.tsv)
  and [480 saves](control_components.tsv) from [9jp](../9jp/README.md).
  [336956](336956.log.txt) verified all 108 continuations from those
  earlier cuts. [337231](review/337231.log.txt) used `558fd59` to
  read this stage's [72 cuts](cuts.zip) at steps 7 and 9 with one
  rank, two ranks with two workers each and four ranks. All 216
  continuations passed 504 component and 1,512 output comparisons.

Recreate the summary from Git using
`python3 -B rust/reports/9jp/check.py --separate | diff -u rust/reports/9jr/summary.tsv -`.
For PBS see the [producer](queue.tsv) and [replay](review/queue.tsv)
settings. Use the [serial comparison](../9jt/README.md) to assess
C++ compatibility separately. Multiple independent whole-body sources
or sinks remain outside this path.
