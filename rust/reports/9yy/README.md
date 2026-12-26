# Free creation in a point binding system

[368835](368835.log.txt) exercised the [binding case](../../tests/turnover.rs) at [c7805012](queue.tsv) with the ordinary and target declarations from [9yw](../9yw/README.md). It exited 101. The pair parser treated a NULL endpoint as a free state transition and reported `expected Name(site), got NULL` before population selection. [9yz](../9yz/README.md) reruns the same test after correcting dispatch (#494).
