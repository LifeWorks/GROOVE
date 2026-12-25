# Concurrent reactions after the plane sweep correction

A first reaction may change a point's state before the sweep reaches
its second partner. Look up that contact's radius using the original
state from which the contact list was built. Preserve the initial [build](receipts.tsv)
and [two repeats](review/receipts.tsv) for #344.

The [corrected runs](ci/receipts.tsv) at `709e4551` use the
[9lr design](../9lr/protocol.md) and driver `5675d7a8`. All 108
histories passed, including the original #343 case. Each history
includes four native and four serial continuations, one import from
the original program and two returns. Each of the 18 histories
completed in 9lr has identical fields and step rows after the change.

The [summary](summary.tsv) separates first-step and final counts.
Two tips can each convert a different point. When they compete for
the same point, the first template wins for all sampled seeds with
distinct labels. The combined case registers one bond and one
conversion in step one. By step ten the bond is gone in every such
case. The shared label includes the bond only while it exists.
[Check](check.py) the label equation at each of 1,080 observations.
These deliberately aligned contacts do not measure reaction rates
in a randomly placed population.

347198 passed all 11 focused tests, 347204 passed 833 serial checks
and 347206 passed 722 functional checks. These suites overlap.
[Reproduction](../../TESTING.md#concurrent-plane-and-adapter-starts).
