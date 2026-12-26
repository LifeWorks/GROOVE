# Effective write periods and geometry

[370679](370679.log.txt) at `1b0cb8af` reused the original control inputs
and C++ outputs of [370629](../9aaq/README.md). One additional [box case](period.zip)
isolates a nondivisible restart request from the sphere. Both solvers save
`timeWrite=4` and `restartWrite=8` given a requested restart interval of 10.
All completed controls except the separately tracked overlap declaration now
load. [options.tsv](options.tsv) also shows the missing automatic empty
transition headers for the aligned and metadata models (#528).

[370683](370683.log.txt) passed all six [schedule tests](module.txt).
An explicit -1 resolves against the new deadline. A molecules section
rounds the interval down to at least one full table period. Neither a
parameter-only schedule nor reconstructing an already written schedule
rounds it again. See [9aau](../9aau/README.md) for every saved cut and table.
