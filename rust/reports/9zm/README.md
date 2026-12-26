# One-way and state-selected axial restarts

[369238](369238.log.txt) at [d6c0211c](queue.tsv) compared two [original inputs](../9zj/reference.zip) using [the replay driver](../../pbs/axial_replay.py). Each [table](axial.tsv) group comprises five paths.

- Start with the original coordinates and seed 17.
- Load the step-one original cut with input or restore the step-two text and RNG alone.
- Continue a native step-one cut.
- Run the stock 316507 binary from Rust text and GSL state at step one.

For each input the 25 count and label rows, 24 ordered pose frames and 20 advanced generator comparisons match. A plain C++ return writes the initial count and starts its coordinates on the next step. The 4,996 active generator bytes were checked after each advance. Both products bind on step one, including the forward-only case with no reverse sampler (#500) and the state-P case (#501).
