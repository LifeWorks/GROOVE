# Intermediate-state MPI controls

[347730 and 347732](receipts.tsv) ran solver `25196f3f` with driver
`e4a535f5`. The nine layouts agree across 216 segments and 912 frame
records. The second conversion is absent in all 24 starts, so the
[coverage requirement](protocol.md) fails. The [summary](summary.tsv)
shows the actual gaps at step one. The second partner's free motion
from the remote probe differed from its motion after placement. The
two nominal gaps give 7.2254 and 7.6517 nm after placement.

[Issue #361](https://github.com/LifeWorks/GROOVE/issues/361) tracks
the fixture. [placement.py](placement.py) derives each archived table
from the corresponding original job directory. The [offline check](check.py)
retains this outcome. See [9mv](../9mv/README.md) for the first
adjustment and [9mw](../9mw/README.md) for the local calibration.
