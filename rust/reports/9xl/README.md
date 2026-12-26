# Resident-only switch on the previous owner path

[PBS 367367](367367.log.txt) used [driver 878a7ea6](queue.tsv).
The initial zero row and next live value of two both passed.
The [parent](resident.tsv) was reopened across four ranks at step one,
adding [two free changes](case/add.inp) without a new type or binding.
The merged totals for `changed,prior,returning` were `0,2,0`. The
reverse channel targets state zero on both existing copies. Its
initial total should be two. The driver exited 1 on this discrepancy.

[9xm](../9xm/README.md) repeats the same [inputs](case/) with #469
fixed. The [initial driver](../9xj/README.md) stopped before this cut.
