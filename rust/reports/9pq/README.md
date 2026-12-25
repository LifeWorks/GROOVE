# Keep earlier contact participants in the free-site test

[348756](348756.log.txt) passed 897 serial tests, including formatting,
lint and documentation checks in the job. [348757](348757.log.txt)
passed 783 release tests. The suites overlap. Both used `fc3539e3`.

The two-change unit test preserves the first contact and the failed
second pair's history. The [crowded integration case](../../tests/gui_pairs.rs)
checks 24 consecutive save and restore steps per seed across seeds
1, 17 and 123. See [the protocol](protocol.md), [original failure](../9po)
and the [repeated distributed comparison](../9pr/README.md). Keep
this as a per-step exclusion test alongside the statistical checks.
