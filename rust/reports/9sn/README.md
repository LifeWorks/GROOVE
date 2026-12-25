# Mixed-label and population baselines on the same solver

All [ten PBS jobs](receipts.tsv) passed on `31d8bb82`. The 69 spatial
tests, 928 serial tests and 807 release tests overlap. A shared free and
contact label starts at zero on the printed schedule. The source and
sink control keeps its initial population count. See
[#418](https://github.com/LifeWorks/GROOVE/issues/418) and
[#419](https://github.com/LifeWorks/GROOVE/issues/419).

* [Box](box.tsv) and [sphere](sphere.tsv) reproduce all 192 segments
  in [9sm](../9sm/README.md), including 1,408 frames and 544 scheduled
  observations across layouts.
* [AR](AR.tsv) and [R](R.tsv) reproduce [9sl](../9sl/README.md) on 40
  segments. Counting just the four-rank runs gives 85 joins and 75
  releases. Of the 160 events, 44 cross a partition. There are 50
  steps with multiple events and 23 with both kinds of event.
* [Population](population.tsv), [death](death.tsv) and [birth](birth.tsv)
  retain the archived 9qa hashes across 639 records.

Run `python3 -B rust/reports/9sn/check.py` from the repository root.
[Queue](queue.tsv) records the PBS scripts, revisions and arguments.
[9sp](../9sp/README.md) exercises two consecutive additions.
