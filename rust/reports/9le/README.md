# Original contacts on an already converted plane

In [#334](https://github.com/LifeWorks/GROOVE/issues/334) the C++ serial
writer kept the contact that caused the terminal conversion. At
`cf5d3f0e` Rust validates this record against the original free
reactants, encounter geometry and kernel in a temporary copy.
The restored particle stays converted. The completed contact creates
neither a bond nor a new trial. The [step-one file](../../tests/fixtures/state_plane/converted-1.txt)
and its [GSL state](../../tests/fixtures/state_plane/converted-1.bin)
come from 346854. [346856](346856.log.txt) passed four tests,
including the original file and two inconsistent variants.

The [two schedules](../9lc/protocol.md) use the final [9ld](../9ld/README.md)
driver unchanged. Each case starts from step one, applies both edits,
splits again at step four and runs through step ten. Native comparisons
check the final snapshot across the later split and eight files on the
three earlier paths. Serial comparisons cover counts, labels, trajectory,
final coordinates and generator state. Returns at steps one and four
also check each subsequent saved GSL state. See the [driver](../../pbs/explicit_rates.py)
for the permitted duplicate final C++ frame.

| PBS | Cases | v49 at the edits | Native | Serial | C++ imports | C++ returns |
|---|---:|---:|---:|---:|---:|---:|
| [346858 slow](review/slow.tsv) | 58 | 12 | 232 | 232 | 58 | 116 |
| [346859 stop](review/stop.tsv) | 58 | 0 | 232 | 232 | 58 | 116 |

All reported comparisons pass. Only the four import verdicts changed
from the prior solver. Twelve slow controls keep the original contact
through both edits. Stopping association before restoring it discards
the history. These short trajectories do not distinguish the schedules
by physical output or random draws. [346860, 346861 and 346862](receipts.tsv)
passed 818 serial, 708 functional and 27 rigid checks, with overlap.

[Reproduction](../../TESTING.md#editing-rates-on-an-explicit-plane)
includes a local check of [the summary](summary.tsv) and prior failures.
