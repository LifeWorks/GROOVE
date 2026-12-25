# Conversions of different dimensions in a single point model

At `22a1bed58ace805c205d9b6ddaf94f7d0d4adeb7` a centered planar catalyst can
act on a soluble substrate and on another planar substrate. A
soluble catalyst can also act on both classes. A conversion leaves
both points free, so it has no contribution to the dimer count.
Retain the one-membrane-partner requirement for mixed binding rules.
Both directions of the restriction are covered by the new tests.

[9ti](../9ti/README.md) preserves the failed addition and #430.
PBS 358227, 358229 and 358236 passed 69 spatial, 937 serial and
816 release tests. See [9tm](../9tm/README.md) for the added
point histories and the receipt checker.
