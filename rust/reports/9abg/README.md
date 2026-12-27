# Serial fragment edits and two independent readers

The original helper workflow depends on a literal twelve-decimal mass, six-line complexes and fixed header and tail lengths. The current [writer](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/io/write_restart.cpp) has variable site and partner rows, six encounter lists, nine lines per complex and two counter sections. See [9abf](../9abf/README.md) for the historical fragments. The current [reader](../../src/bin/nerdss-data/restart.rs) edits section records, retaining precision, template order, monomer order, reciprocal indices, encounter records, reverse pools and the absolute clock. [User commands and limits](../../DOWNSTREAM.md#serial-checkpoint-fragments).

| PBS | Revision and driver | Result |
|---|---|---|
| [372602](372602.log.txt) | 6586967a | 45 passed, 1 failed. #559 exposed a final zero counter without a following blank line. |
| [372635](372635.log.txt) | 60898dd8 | Both binaries built. #560 omitted the data target from the test archive. No comparison ran. |
| [372657](372657.log.txt) | 60898dd8, ca8731c2 | [46/46](data.txt), both shell callers and all continuations passed. Clippy passed. Original executable from 316507 verified before use. |

See [job status](receipts.tsv), [results](continuation.tsv), [edited files and returned outputs](edited.zip), [tests](../../tests/data.rs) and [driver](../../pbs/restart_fragments.py). A dash means the field does not apply. The first two jobs remain failed in the record.

* `flat_free/states-5`. 12 particles at iteration 5. Removing free A in U leaves original slots 1, 5 and 8, now 0, 1 and 2. Counts are 3 particles, 3 lipids and 6 units. All 108 original complex lines are available separately. The final empty list ends at its count as in the original fixture.
* `labeled_pair/bound`. Two linked particles at iteration 1. Selecting U keeps both, including the contact record, two directed partner references and reverse selection order. All original tokens agree.
* For each archive both historical command names yield identical complete file sets. The original serial executable and Rust standalone reader resume with the same unmodified stream. The two readers agree on the full count timeline, final coordinate file and final generator bytes. A native stop two steps later and a restart from that cut also agree with C++ over the suffix. The final native archives equal the uninterrupted Rust results byte for byte. Only a duplicate identical terminal count row is suppressed.

The numerical state belongs to an edited system. The cut does not preserve identities across a change in copy numbers. The mapping files make that change explicit.

[Original log copies](original-logs.zip) retain terminal spaces and final blank lines stripped from the displayed text logs.
