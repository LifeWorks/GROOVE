# Soluble wall tests with 120 independent starts

[336355](before.tsv) reproduced all 60 sphere histories, including
the corrected A and B decisions from [9jl](../9jl/README.md).
Three of the 60 box histories diverged. The C++ program formed
C2–A15 at step 6, C13–A0 at step 7 and C20–A0 at step 9.
The Rust serial mode reported a span cancellation in each case.
[336357](336357.log.txt) captures the first missed join (#299).

At `1d80ef3` the box translation also handles changing soluble
populations in serial mode. [336358](joins.tsv) matches all 120
histories on all five comparisons in the [protocol](protocol.md).
There are 24 previous and 96 new starts, each with 11 frames and
ten generator records. The [summary](summary.tsv) accounts for
206 associations and 185 releases. The driver also checks the
wall and the 1 nm bond length from printed site coordinates.

[The seven-site control](seven.tsv) retains the original two
rejections in default mode. In serial mode one pair forms and all
ten subsequent samples agree with 311745. [336374](review/336374.log.txt)
checks the four saved histories from [Git](joins.zip).

[336356](336356.log.txt) reused the [updated controls](../9jl/README.md).
Both [standard](standard_cuts.tsv) and [diagnostic](diagnostic_cuts.tsv)
cut tables are unchanged from [9jk](../9jk/README.md), with 50/96
and 51/96 returns respectively. 336365, 336367 and 336369 reproduce
the three 9jl tables after the box change. 336359, 336361 and 336363
pass 18 focused, 787 serial and 678 functional tests. See
[receipts](receipts.tsv) and [commands](../../TESTING.md#soluble-joins-and-third-particles).
