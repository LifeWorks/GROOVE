# Independent point changes and newly eligible partners

The point compiler in `41b9e29` keeps one free state change per
(type, state), including declarations without a release coupling.
Only an explicit coupling adds a release action. Unlabeled changes
use the original serial default label and keep their own forward ID.
The inverse P to U action runs at most once on an eligible free site.

[Job 335377](335377.log.txt) stopped at a reversed product order after
[24 rows](partial.tsv). The corrected driver reads bound species by
name and checks the original ordered headers separately
([#274](https://github.com/LifeWorks/GROOVE/issues/274)).
On the same solver [335385](mapped.tsv) then matched 186 of 216.
The 30 differences occur when the reverse change enables immediate
binding. In `37181de` a successful free change skips a diffusion
proposal while leaving the new state available to the contact scan.
Freshly dissociated sites remain ineligible until the following step
([#273](https://github.com/LifeWorks/GROOVE/issues/273)).

[335386](returns.tsv) matched 216 of 216 and the previous 186 rows
are unchanged. The grid uses two shapes, three labeling and coupling
modes, three declaration orders, three initial contacts and four
seeds. There are 138 traces returning from P, of which 30 bind
immediately. Check the species header, counts, site and COM positions,
random state for ten steps, native continuation, both C++ exchanges
and observables in all five outputs. E and F denote the bound partner,
P the unavailable state and a dot free U. The cut is after step 1
or 3. The [summary](summary.tsv) counts trace occurrences per case.

[Receipts](receipts.tsv) and [submission records](queue.tsv) include
the serial and functional controls with overlapping coverage. Replay
`python3 -B rust/reports/9im/check.py | diff -u rust/reports/9im/summary.tsv -`
at the repository root.
