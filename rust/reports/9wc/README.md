# Marked origins after recovery changes

[364682](364682.log.txt) and [364689](364689.log.txt) used `492160ad`
and driver `c5ed49eb`. All seven cuts in [9vz](../9vz/README.md)
agreed across native, automatic and explicit owner imports. All 736
segments and 3,008 frames passed. Compared with `b108030a` there
are 48 changed [bulk](bulk.tsv) and 24 changed [plane](plane.tsv)
segments, all from active and pause cuts. All serial digests are
unchanged. Use [the paired replay](../9wd/check.py).
