# A single free visit per B

With [the same probe](protocol.md), [355880](355880.log.txt) on
`31d8bb82` accepted [all 24 impossible first-step subtotals](before.tsv).
[355949](355949.log.txt) on `4b589bc8` rejected [all 24](after.tsv).
Both reloaded the 24 original cuts with identical native bytes.
The fixed-population visit bound counts each participating type once
per label, even if both free directions use it. Models with population
edits retain the allocation-based limit. [355954](355954.log.txt) and
[355961](355961.log.txt) passed 929 serial and 808 release tests.
See [#421](https://github.com/LifeWorks/GROOVE/issues/421) and
the [combined checker](../9sr/check.py).
