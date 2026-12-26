# Point population edits with contact and state records

[371446](371446.log.txt) on `9dbe52bc` reproduces
[#537](https://github.com/LifeWorks/GROOVE/issues/537) and
[#538](https://github.com/LifeWorks/GROOVE/issues/538) at [preflight](preflight.tsv).
The [two original GUI cases](original.zip) retain the prescribed contact.
One generates B in state P before a binding declaration with a labelled
release. The other puts a free sink before a contact conversion.
[371489](371489.log.txt) at `cd7d1b47` reuses the C++ files from
316507 via 371446 for all [19 comparisons](edits.tsv). The script
compares final values and keeps the raw copy count verdicts.

* All five original cut imports, five Rust text imports and five C++
  returns completed. Across the [saved files](states.zip), all 19
  comparisons matched final poses, generator, last transition block
  and last observation. The two exports and five tagged returns had
  identical native snapshots. An original import compares with the
  original executable. A tagged import or C++ return compares with
  native Rust. A dash denotes an unavailable native file.
* The original binding table reads `0,1,0,1`. At step 9 the new B
  has local state 1 and label P with the old U index
  ([#105](https://github.com/LifeWorks/GROOVE/issues/105)).
  Counting the free particles and the pair gives `0,0,1,1`, the Rust
  result. Both C++ returns which cross the birth repeat the historical
  discrepancy. The return after the birth at step 9 agrees on every
  checked quantity. A tagged file with that wrong index is rejected.
* The original conversion table reads `0,2,0`. The free A and P
  endpoints give `1,0,1` ([#126](https://github.com/LifeWorks/GROOVE/issues/126)).
  Both C++ returns from a Rust file agree on the corrected counts.
  The [driver](../../pbs/edit_records.py) independently counts the
  last original site labels and links for each input. It requires
  the Rust result on both inputs. The nine original count differences
  remain visible in the table.

[371509](371509.log.txt) isolated
[#539](https://github.com/LifeWorks/GROOVE/issues/539). A standalone
model reconstructed from the same archive had a different input hash.
`977a156e` maps an equal writer and source on PC1 to the reconstructed
base only for the same text. All reaction records and channel checks
still apply. Earlier rates require the original files. [371547](371547.log.txt)
passed the [targeted test](case.txt) and all [seven standalone cases](module.txt),
including native restoration, a mismatched writer, missing history and
a tagged incorrect site. [371567](371567.log.txt) passed 1,007 tests
with 59 explicit skips, formatting, clippy and documentation checks.
See [launches](queue.tsv), [receipts](receipts.tsv) and
[standalone test](../../tests/standalone.rs).

[Original log copies](original-logs.zip) retain terminal spaces and final blank lines stripped from the displayed text logs.
