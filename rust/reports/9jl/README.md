# Two independent spherical join decisions

The [original comparison](../9jj/README.md) diverged for two
creation-only starts with seed 17. [336338](336338.log.txt)
reproduces both failures. [336339](336339.log.txt) isolates the
first correction. [336340](336340.log.txt) passes both controls.

* **A at step 5**. The first pose needs a third-body site test
  (#296, related to #21). The code checked only centers during
  turnover. At `58854b0` both fixed and changing soluble systems
  also check the first component against all external sites at
  1 nm, then the second against free reactive sites at sigma. The
  rejected pose leaves C2–A0 and B1–A8 as in 311745.
* **B at step 7**. A0 and B14 need a shared translation at the
  outer sphere before testing the span (#297). The two components
  use their centers and all their sites. The first change at
  `2a85d18` also moved the default seven-site control. 336343 and
  336344 exposed the default change (#298). `f20e423` limits this
  translation to serial compatibility mode. 336351–336354 pass
  786 serial, 677 functional, 17 focused and 50 spatial checks.

[336341](sphere.tsv) matches 12/12 sphere starts with creation
and 24/24 cuts in each direction. All 96 native cuts pass, including
the 36 cases without a C++ reference (#232). [336342](box.tsv) and
[336349](diagnostic.tsv) change just B, state, seed 1 at step 10.
A system rejection replaces a bond. The diagnostic now matches all
counts on that input, but still differs in generator state.
Keep the overall box results of 20/48 direct and 49/96 on return.
See [summary](summary.tsv), [receipts](receipts.tsv) and the
[expanded independent comparison](../9jm/README.md).

336346 and 336348 reproduce [9ji](../9ji/README.md) and
[9ix](../9ix/README.md). Keep the five intermediate tables from
336347 and 336350, including the two sphere differences specific
to `2a85d18`. [9jn](../9jn/README.md) checks the final owner
decisions. See [reproduction](../../TESTING.md#soluble-joins-and-third-particles).
