# Directed template edits in serial and RX1 continuations

Use [9jr](../9jr/protocol.md) templates and coordinates for the six
ordered pairs of source and sink with the original 9ji rates. In
each geometry run direct removal and a state-specific sink on
seeds 1, 17, 123 and 832. Require conservation of each site's count,
the initial source in U, all new members of that source in P for the
stateful model, and the sink alone eligible for removal. Check
birth and retirement counters and activation of the sink. Compare
the native restart and the RX1 handoff back to Rust at steps 2 and
6, including all remaining generator states, counts, labels and XYZ.

As in 9jj use 316507 and 317429 for separate box comparisons. Preserve
the sphere removal limitation in #232. Report any incomplete reference,
first count and generator differences, header and final XYZ plus
the two import directions for each cut. Rebuild both C++ executables
with the current ID handoff and check each marker from the cut to
step 10. Keep original results and controls distinct. Verify that a
source can gain IDs and the sink alone can lose an original ID.
