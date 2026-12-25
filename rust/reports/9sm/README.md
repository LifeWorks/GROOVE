# Shared output at time zero

[355027](355027.log.txt) and [355034](355034.log.txt) at `b722da6c`
matched all [96 box](box.tsv) and [96 sphere](sphere.tsv) runs.
That is 1,408 frames and 544 scheduled observations across repeated
layouts. The 9rq fresh and native controls alone have 19 changes in
the state of B, 20 joins and 20 splits. The eight orders in each
geometry include shared and separate labels. A single mixed label
prints zero on the first row while retaining its baseline for the
next step. See [#418](https://github.com/LifeWorks/GROOVE/issues/418).

The new shared-label test passed. The broader change broke the existing
population-only initial count. [355042](355042.log.txt),
[355050](355050.log.txt) and [355059](355059.log.txt) all report the
same failing test and exit 101. In each run the other 68 spatial tests
passed. Keep the three exits for
[#419](https://github.com/LifeWorks/GROOVE/issues/419).
[9sn](../9sn/protocol.md) limits the change to contact models and
repeats these runs alongside the original population cases.
