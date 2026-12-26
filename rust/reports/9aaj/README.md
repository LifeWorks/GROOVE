# Coupled regression after sharing contact geometry

At `7c12b6a2`, [370203](370203.log.txt) passes the [new soluble test](case.txt) and all 354 active coupled tests. The 41 ignored cases remain separate. The test checks the actual seven-site state vector, free graph, event count, physical copy row, exact native continuation and rejection of a changed catalyst site.

The serial initializer and coordinate translator both identify a two-site catalyst by its template topology. [370204](370204.log.txt) checks the shared contact path with the [369756 archive](../9aaa/README.md). All [15 paths](surface.tsv) pass, including both stateful cases and the single-rod control. See [370183](../9aai/README.md) for the distinct soluble case.
