# Rigid parent observer before the owner fix

[PBS 367330](367330.log.txt) stopped at the [parent](queue.tsv) with
the single label `prior`. Output starts at `0,0` and continues with
`3e-07,2`. The first driver expected only the second sample (#470).
The addition had yet to run. See [9xk](../9xk/README.md) for the
same failure on the modified solver and [9xl](../9xl/README.md)
for the corrected parent check on this solver.
