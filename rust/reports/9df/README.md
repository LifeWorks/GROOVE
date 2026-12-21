# Free and release-coupled state counts

The [replay commands](../../TESTING.md#coupled-state-labels) use
`cdc782033446855fc053d66680093c46f82e1a32`. PBS 317228 passed 598 serial
workflow tests and 317229 passed 509 release functional tests, with
overlap between the suites.

## Independent reconstruction

Job 317226 ran [120 unmodified serial cases](reference.tsv) based on
the GUI point model. Five schedules, two directions, three naming
schemes and four seeds gave [1,200 samples](samples.tsv). At every step
the free A count plus the bound count is one. The free B states plus
the bound count also sum to one. The free target count can only rise.
[The checker](check.py) uses the preceding bond to distinguish 60
changes at release from 36 changes on free particles. The other 24
cases retained the original state.

An observed change to the template's first state starts with its initial
copy count. Other changes start at zero. A name shared with an earlier
binding rule starts at zero and follows current bonds plus accumulated
changes. The same declaration counts both routes to the target.
The native v38 record wraps the existing v26 point state for these cases.

## Continuation

Job 317230 matched all [fresh cases](population.tsv), including the
final coordinates and all ten random streams. At steps 1, 4 and 9,
[360 splits](exchange.tsv) matched subsequent counts, labels and final
random streams for Rust reading its export, Rust reading C++ and C++
reading Rust. The Rust export retained the exact state. Of the C++
inputs, 288 led to the exact native file. Only coordinates differed
in the remaining 72, by at most 1.78 × 10⁻¹⁵.

PBS 317232 ran one four-rank MPI trajectory per case and one local
contact split from four ranks to two ranks with two threads each.
All 7,800 files in [360 segments](parallel.tsv) matched the serial
counterparts byte for byte. Job 317239 verified the raw files against
the archived tables at `6a81753`, including event blocks, transition
tables, split output and repeated terminal C++ samples.
