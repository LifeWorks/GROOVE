# Counting free and catalytic switches in rigid bodies

`d916b61c41ce4f525a70ac55c4306a0f9e7e1374` carries a cumulative
counter for each observed switch. Native v44 wraps the existing rigid
layout and appends those counts in label order. A serial file combines
the count with the number of current bonds sharing the label. The reader
subtracts that bond contribution and restores the cumulative value.
Models with only observed bonds retain their original layout.

| Switch position | Direction | Split at 1 | Split at 3 |
| --- | --- | --- | --- |
| First | U to P | 318175 | 318181 |
| Last | U to P | 318179 | 318183 |
| First | P to U | 318184 | 318180 |
| Last | P to U | 318182 | 318176 |

Each job repeats the 24 physical [release cases](../9bt/README.md)
with four label schemes. All 768 runs matched the C++ baseline 316507,
including 576 with v44 and 192 with the original v5. Free and catalytic
changes each add one. For a label declared on the switch first, a
return to the first state starts at the initial copy count. A bond
declared first initializes a shared name to zero.

[Each row](counts.tsv) lists 11 values from steps 0 through 10 in each
of the switches and bonds columns. The new state is terminal and cannot
bind through that site. Its copy number therefore supplies an independent
count of changes. In the deterministic catalytic example the first
four steps give bond counts 1, 0, 1, 0 and cumulative changes 0, 1, 1, 2.
The shared column reads 1, 1, 2, 2.

318190 and 318191 replayed 8,256 fresh samples with 1,152 changes
across the label and restart variants, plus 2,304 continuations.
The 29 distinct output series each correspond to one file digest.
The check covers both serial directions including the values saved at
the cut, the native final state and a per-step generator comparison.
318177 and 318178 passed 714 and 616 checks respectively, with overlap.
See [reproduction](../../TESTING.md#rigid-state-observations).

These cases use two identical two-site bodies and one switch. They
isolate declaration order, the direction of change and the distinction
between live bonds and cumulative events.
