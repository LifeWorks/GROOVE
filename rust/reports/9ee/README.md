# Whole-body birth, selective loss and replacement

`0e4e938` resolves whole-body rules by site name on a single soluble
template in a box. New sites start in the requested states. A removal
requires a free molecule matching all named states. Version 18 supports
creation and version 24 also preserves the monomer pool order. In
[#163](https://github.com/LifeWorks/GROOVE/issues/163), two initial bodies
retired and the surviving six had IDs 2 through 7. Without RX1, the
old import assigned IDs 0 through 5. Solver `cf2d89b` requires RX1 for
possible replacements, including when total population increases.

## Reference runs

Driver `84cb4d0` uses three, four and seven sites. Each width has four
modes, two free-switch rates and four seeds. The last site distinguishes
the population states. Each reference sees the same 96 Rust cases,
854 births and 24 removals over ten steps. The two comparisons share
these events. A fresh match requires identical headers, counts, RNG
sequence and final printed coordinates.

| PBS and reference | Fresh | Native at 1 and 3 | C++ to Rust at 1 and 3 | Rust to C++ at 1 and 3 |
|---|---:|---:|---:|---:|
| [317428 standard](standard.tsv) | 39/96 | 96, 96 | 48, 42 | 39, 39 |
| [317429 diagnostic](diagnostic.tsv) | 87/96 | 96, 96 | 72, 66 | 96, 96 |

316507 includes #88. The diagnostic copy adds only #105 and #106 for
the birth species index and sink selection. All 192 diagnostic imports
of a Rust export back into Rust recovered the live IDs, cursor, count
tables, final coordinates and remaining random states. The untagged
C++ inputs include 24 mixed cases per cut without a recoverable ID
history and six loss cases at the later cut that have already lost
a molecule. They are explicitly marked RX1. The ordinary control also
retains the birth and removal differences.

## Changing only the initial RX1 record

[317433](origin.tsv) at `cf3dec7` repeats the 24 mixed cases using the
same diagnostic executable and two identical step-zero saves apart from
the ID extension. The untagged runs reproduce all fresh C++ trajectories.
The tagged runs reproduce the Rust final coordinates, counts and RNG
streams. [#164](https://github.com/LifeWorks/GROOVE/issues/164) remains
visible in the nine trajectories with slot reuse. The C++ writer emits
the retirement frame before sorting survivors. On step 3 for seed 123
or step 9 for seed 832, the coordinates agree up to the recorded
permutation. Without RX1, subsequent motion draws go to different bodies
one step later. With RX1, the next frame agrees in order as well.
This retains the production writer and both earlier reference baselines.

317430 first exposed the different start steps of the count and XYZ
outputs. 317431 first compared in file order on the retirement frame.
The final test requires the precise transient ordering, an increase in
retired IDs and equality of every whole-body pose on that frame.

317420 and 317421 passed 633 serial and 544 overlapping functional
checks. 317422 and 317423 reproduced the two-site and fixed-body tables.
317424 and 317425 passed 634 and 545 checks after #163. 317426 and
317427 reproduced both [two-site controls](../9cp/README.md). 317435
at `76c429d` verified raw outputs. See [commands](../../TESTING.md#order-after-whole-body-removal).
