# Per-class counts for reversible point bonds

Solver `adb4e889` permits soluble, mixed and two-lipid point bonds
on one grid. Each bond increments its own cumulative counter. Neither
release nor a contact without a bond adds a count. The native v52
header carries the prior point layout and the three totals, in the
same order as the serial text histograms. Single-class models retain
their previous layout. Loading them recovers the class from the actual
bond rule even in the presence of inert membrane templates.

[359200](359200.log.txt) passed 69 spatial tests. [359209 and 359218](receipts.tsv)
failed on the old mixed input guard. The latter also ran the new
three-class continuation test successfully. [#433](https://github.com/LifeWorks/GROOVE/issues/433)
was corrected by `2abb4b84`. The [repeats](fixed/receipts.tsv) passed
939 serial and 818 release tests, with overlap. The original invalid
rate guards remain. The soluble homodimer with an inert lipid now
has a positive serial exchange test. The three-class case binds
three pairs on step one, releases all on step two and checks
cumulative bins and continuation at steps one through six.
