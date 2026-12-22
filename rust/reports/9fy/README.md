# Signed whole-body population observations

At `c1e7c116cabf442a6f6c03a1f16d67cb9992ec5a` a source contributes
one per created particle and a sink subtracts one per retirement.
The first declaration initializes the counter. When a bond declares
the shared name first, removals can bring that total below zero.
The native v44 wrapper retains cumulative edits separately from
current bonds. The serial reader deducts live bonds from the saved
signed total.

Each scheme repeats the same [96 physical cases](../9ee/README.md)
with three, four or seven sites. The last site can switch once. New
bodies created in the terminal state never count as a switch. A sink
removes only initial-state monomers. The totals per scheme were 854
births, 24 retirements and 176 switches. Each original pair starts
with two bodies.

| Job | Scheme | Value after the initial row | Lowest value | Highest value |
|---|---|---|---:|---:|
| 318221 | distinct | Initial copies plus births, initial copies minus losses, and switches in separate columns | 0 | 17 |
| 318222 | shared | Live body count | 0 | 17 |
| 318223 | overlap | Net population change plus live bonds | −1 | 15 |
| 318224 | all | Previous expression plus switches | −1 | 25 |

## Comparing the references

[The table](counts.tsv) compares complete observable time series.
318225 is the ordinary reference 316507 with distinct labels. The
other four use the #105 and #106 diagnostic copy. 318226 reruns the
same physical inputs with no labels. All six counts, coordinates and
RNG comparison tables matched the corresponding older 317428 and
317429 results. The full physical comparison therefore remains 39/96
ordinary and 87/96 diagnostic, with #164 documented in 9ee.

| Observation comparison per scheme | Fresh | Text at 1 and 3 | Imported continuation at 1 and 3 | Return at 1 and 3 |
|---|---:|---:|---:|---:|
| Ordinary, distinct | 69 | 96, 81 | 48, 42 | 69, 72 |
| Diagnostic, each of four schemes | 96 | 96, 96 | 72, 66 | 96, 96 |

For either reference, 24 and 30 untagged imports respectively require
the missing RX1 history. All 960 native splits and 960 imports of Rust
exports with RX1 matched. 318232 identified the serial single-column
zero-time convention in the reconstruction. 318233 and 318234 compared
all saved samples using IDs at every step with simultaneous births
and losses. The trajectory, generator, species and final positions
matched the unlabelled Rust control for every run.

318227 and 318229 passed 716 and 618 checks with overlap. See
[commands](../../TESTING.md#whole-body-observations).
