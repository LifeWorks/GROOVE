# Serial exchange for GUI points and independent removals

The solver and serial peer are `e72f9ea301c96ba6a15928efeff72496864d7260`.
The exchange scripts are `7b6875059434d44a680b4964c3bd2d299ba35007`.
[Commands](../../TESTING.md#gui-serial-exchange) and [record checks](check.py)
cover the 17 [GUI controls](../9cw/README.md) and four population inputs.
The two directions use different executables. Incoming files come from
the established 316507 C++ build. Outgoing files use the same objects
with the updated serial driver. Both share the serial GSL stream format.

## Comparisons on capybara

| Job | Evidence |
| --- | --- |
| 317144 | The original 50 GUI checks, 17 exports and 187 frame comparisons match the archived results. |
| 317145 | 489 functional tests passed. |
| 317146 | [221 GUI rows](exchange.tsv), [30 additional splits](independent.tsv) and [132 paired restart checks](identities.tsv) passed. |
| 317147 | The 69 physical controls match the [existing list](../9cs/passed.txt). Some also run in the functional job. |
| 317148 | Serial offline build and native continuation passed. |

Each GUI model ran to step 10. At steps 1, 4 and 8, Rust imported
the baseline checkpoint, reloaded its own text, passed its text to C++,
then imported the serial peer's final checkpoint. All 221 rows including
the 17 baseline runs agree on printed final coordinates, the final count
row, the last transition block and GSL state. This compares final
observations. It does not require identical trajectory file headers.

| Source of Rust snapshot | Exact | Only coordinates differ | Original IDs missing |
| --- | ---: | ---: | ---: |
| Rust text reloaded into Rust | 51 | 0 | 0 |
| Original C++ checkpoint resumed in Rust | 13 | 36 | 2 |
| Updated C++ peer returned to Rust | 7 | 44 | 0 |

Across the 153 snapshots the largest absolute coordinate difference
was 1.4210854715202004e-14 nm. The legacy ID cases are the two sink
inputs at step 8. The baseline file has live slots but no retired IDs.
On that path the importer assigns a new dense sequence. Use a native
checkpoint or an RX1-aware peer when stable identity matters.

## Why another 30 splits

The first 153 output checks in 317116 on 6db020e all matched printed
results. Comparing the underlying records revealed two additional
differences. [#134](https://github.com/LifeWorks/GROOVE/issues/134)
lost the survivor at slot 6 with ID 10, resetting the next ID from 12
to 10. [#135](https://github.com/LifeWorks/GROOVE/issues/135) reordered
a spectator relative to a removable type. Rust commit e4a8fdd writes the
live slot order and ID cursor in RX1, with an optional RO1 permutation.
Readback verifies that each removable type still follows its monomer list.
50311f7 tracks the optional data across C++ vacancy reuse and compaction.
The original physical update order is unchanged.

The [old peer](old-peer.tsv) in 317142 lost identity data in every row.
Its binary was identical to the baseline because the Makefile missed
driver and local-header prerequisites. [#136](https://github.com/LifeWorks/GROOVE/issues/136)
fixes the dependency. 317143 confirmed a new link and 317146 checks the
up-to-date build, simulated driver-only and header-only changes, and
the MPI build command.

The independent models on seed 123 split after every nonfinal positive
step. For every later observation the driver compares the full RX1
record and GSL file byte for byte. The 132 comparisons revisit 30
distinct model and step combinations. Growth and reuse exercise 66
nontrivial permutations. The zero-rate case keeps 25 particles. A
separate input removes its only particle at step 1 and creates ID 1
at step 3, with next ID 2 even after the population vanishes again.
