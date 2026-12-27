# Uncorrected timing observations on the final solver

PBS 376274 ran the eight supported combinations for the [candidate](../9adw/README.md). All 32 invocations completed and preserved their repeated copy-number and final coordinate digests. This is also the source of the exact 0.2.0 and 0.1.0 binaries reused for [the corrected comparison](../9adz/README.md).

[#635](https://github.com/LifeWorks/GROOVE/issues/635) identified a timer problem. Python 3.9 on this host periodically checked the status of children when given a timeout. A process could finish before the next poll by up to one interval of 50 ms, excluding other scheduling noise. For example, three peer sphere measurements fall between 0.665897 and 0.666024 seconds. Use the replacement timings for performance decisions. The same limitation applies to uncorrected wall times in the [pilot](../9adp/README.md), [initial comparison](../9adr/README.md) and [first candidate](../9adu/README.md). Output identities, independent in-process clocks and scientific comparisons are unaffected.

[All processes](376274.cpu.tsv) · [original summary](376274.summary.tsv) · [executables and inputs](376274.input-hashes.tsv) · [hardware](376274.hardware.txt) · [log](376274.log.txt) · [checksums](logs.sha256) · [submission](queue.tsv) · [queue sample](scheduling/decisions.tsv) · [receipt](receipts.tsv).
