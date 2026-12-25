# Convergence with a known initial substrate

Solver `0e3a7106` accepts two starts such as U and Q both converting
to P. Each particle keeps the initial state associated with its
permanent ID. A topological pass finds the one predecessor for each
reachable pair of initial and current states. The restored label
check counts visits to each directed edge. Two catalysts acting on
the same edge can still carry independent, shared or silent labels.

The probability from a previous encounter with the same catalyst
now uses the predecessor selected by this point's original state.
The file layout is unchanged. A path from U directly to Q and a
second path from U through P to Q remain ambiguous. Cycles and
unpopulated disjoint substrates remain outside the supported input.

[348622](348622.log.txt) passed 45 plane tests. They include a
second conversion with one catalyst after a stop and reactivation,
mixed initial states and rejection of a wrong label with the right
product and total. [348623](348623.log.txt) and [348624](348624.log.txt)
passed the overlapping 889 serial and 777 functional checks.
Repeat the [recorded scripts and arguments](queue.tsv) on PBS and
check [9pe](../9pe/README.md) against stock.
