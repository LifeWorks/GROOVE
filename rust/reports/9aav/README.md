# Input, point contact and checkpoint regression

Solver and tests at `4635214b` retain the [370829](../9aau/README.md)
runtime. [370841](module.txt) passed all seven schedule and checkpoint
tests, including native v55 and standalone serial recovery of both partner
and displacement cancellations. [370842](case.txt) passed the one- versus
two-owner third-body test. All ten steps agree with and without the nearby
blocker. The allowed control forms a bond.

[370865](370865.log.txt) verified repository output conventions, format,
strict Clippy across targets, **1,001 passed, 0 failed, 59 ignored**, and
Rust documentation with warnings denied. Focused tests overlap the serial
suite. This is a module gate. MPI scaling and the frozen final suite remain
separate. [Queue choices](scheduling/decisions.tsv) and [receipts](receipts.tsv)
preserve every submission.

[Original log copies](original-logs.zip) retain terminal spaces and final blank lines stripped from the displayed text logs.
