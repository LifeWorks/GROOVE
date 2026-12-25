# Remove stale encounters after voting

[348838](348838.log.txt) passed the 61 spatial integration tests.
[348840](348840.log.txt) passed the 899 serial tests including the
mixed model and remote halo tests from [the protocol](protocol.md)
plus formatting, lint and documentation checks. [348842](348842.log.txt)
passed the 783 release tests. These suites overlap.

Solver `ed665a8f` uses the first trial halo for the selected IDs from
the **pre-move** positions. Once the trial has converged, discard
other histories involving either endpoint. Doing this last prevents
a restored group from reintroducing a discarded record. A contact
conversion retains the encounter for the selected pair, including
the earlier kernel when needed. Dimer, migration and restart formats
stay unchanged. See [the original discrepancy](../9pr/README.md).
