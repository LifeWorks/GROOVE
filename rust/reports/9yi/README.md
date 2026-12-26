# Continuation with both identity and passage

[368255](368255.log.txt) passed the [focused case](../../tests/coupled/transit.rs) at [cfc9e647](queue.tsv). For rates and free targets it checked both sides at all ten cuts and continued cuts 1 through 9. Native and input-paired serial continuations reproduce the entire snapshot. A standalone import reconstructs a model with a different writer fingerprint. The test verifies this explicitly, checks the layout and compares all of the remaining continuation data (#490). It also switches off turnover from a saved cut and rejects an unrelated negative rate.

The [serial writer](../../src/export.rs) keeps RX1 before the passage geometry. The [reader](../../src/legacy_assembly.rs) counts the current type of each identified survivor (#488). The result covers Rust import of the exported serial format. It does not establish that an original executable preserves both extensions on subsequent writes.
