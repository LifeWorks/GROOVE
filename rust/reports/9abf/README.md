# Python 3 and historical restart fragments

PBS 372536 compared the five entry points in `986f62a5` with `b35aff8c` on capybara. [The driver](../../pbs/fragment_helpers.py) runs under Python 3 on exported copies. See the [receipts](receipts.tsv), [job log](372536.log.txt) and [per-command observations](fragments.tsv).

* #555. The five original files fail to parse at lines 75, 62, 64, 63 and 65 respectively. All five corrected files parse and run. For the remaining two controls the archived copies receive only the print conversion inside the job directory.
* #557. The extractor sees zero complex rows on early read. After closing the staging writers it returns precisely the 108 rows of [the serial cut](../../tests/fixtures/flat_free/states-5.txt) in `complex.inp`. The full stage retains the empty-list trailer. The molecule text also matches.
* #558. On the historical six-row layout, two retained particles map 0 to 0 and 1 to 1 in both tables. Both second passes formerly copied `1 2.5` from the last separation into the vacant list. Both now write `0`.

The last four files implement a historical layout. Their output is not a complete modern checkpoint. [#556](https://github.com/LifeWorks/GROOVE/issues/556) tracks the current nine-row format and complete restart.
