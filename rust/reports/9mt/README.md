# Independent second-state checks

Solver `25196f3f` adds checks of both supplied plane encounter poses
and a branched restart addition. [347683](receipts.tsv) passed all
26 directed tests. Driver `5d388938` derives the second-state flag
from every replay, addressing [#360](https://github.com/LifeWorks/GROOVE/issues/360).
[347698 and 347700](audit/receipts.tsv) replayed 72 starts from 9mp,
with 48 second conversions. Each of 720 step records matches 9mo.
The [9ms](../9ms/README.md) corrected audit tables and run outcomes
remain identical, with 144 successful imports and 144 returns.

[347685, 347687, 347689, 347690 and 347692](control/receipts.tsv)
rechecked 318 prior starts, including the 1,980 saved time points
from the single and alternate product cases. All eight tables match
the originals. The [summary](summary.tsv) lists each reference.
Use [check.py](check.py) for the independent event and file checks.
In the next regression run the 9mt/audit pair with all six tables.
The 9mo failures and the 9ms driver are historical controls.
