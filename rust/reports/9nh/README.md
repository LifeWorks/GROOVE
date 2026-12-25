# Successive conversions after regional handoffs

[347992 and 347993](receipts.tsv) ran solver `d2ab6ba9` and driver
`a3a8d35b` on craven and capybara. Both met the [protocol](protocol.md).
For 24 starts, five pairs of decompositions matched all eight output
streams, including the restart from the paused third reaction on
a different grid. [check.py](check.py) independently checks the
384 segments and 2,160 frames. Each observation scheme follows the
same state history within its rate, order and schedule.

The [summary](summary.tsv) distinguishes three paths. Without edits,
the lower second rate reaches R while 10000 stops at Q. The slow
intermediate alone reaches R but applying both edits at step one
leaves P. The stop intermediate alone retains P. Reopening at step
one yields Q on the next step. When the third rule is separately
stopped and reactivated at step two, all 12 stop starts reach R.
These are distributed histories for seed 123. See [9ni](../9ni/README.md)
for serial exchange with the second interruption.
