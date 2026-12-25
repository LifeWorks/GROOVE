# Optional distributed startup measurements

[358737, 358739 and 358741](receipts.tsv) tested `7bd4f5ba`. Space
passed 69 tests, serial 937 and the release selection 816. The
selections overlap. The local exchange test checks CLI dependencies,
invalid modes, the observed initial step and exact checkpoint,
event and exchange outputs with and without startup timing.
[9tp](../9tp/README.md) checks both modes on two nodes.
[9tq](../9tq/README.md) covers nonzero entries and a pause.
