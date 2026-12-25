# Verified secondary contacts on distributed plane restarts

[347759 and 347762](receipts.tsv) tested `25196f3f` with driver
`d6e0a253`. A second placement probe in the local region fixes
[#361](https://github.com/LifeWorks/GROOVE/issues/361). All 24
[measurements](summary.tsv) are within 0.001 nm of 1.005 or 9 nm.
The two first-step probes use no later reaction outcome.

The 12 closer starts convert twice when activated. The 12 remote
starts stay intermediate. Both paths stay intermediate through step
three under the first edit. [check.py](check.py) checks all 216
segments, eight output streams on equivalent runs and 912 records,
including changed ranks at step five. Use this pair and its six
tables in the next common regression. Keep [9mu](../9mu/README.md)
and [9mv](../9mv/README.md) as separate fixture controls.
