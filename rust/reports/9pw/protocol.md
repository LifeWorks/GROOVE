# Return to a starting plane state

Extend the earlier acyclic [9pd](../9pd/README.md) graph with one
isolated directed cycle. Keep all existing acyclic conditions.
From the starting state and terminal state, count the shortest
possible sequence for each point. The remaining steps determine
how many complete turns it can still have made. Each additional
turn contributes once per directed edge. Verify stored labels
against these capacities including shared and silent channels.

Compare the label assignment with exhaustive enumeration over two
edges, two labels, a silent channel, one unrelated edge and up to
three extra turns (4,900 comparisons). Include an aggregated example
with a trillion events. Check two successive conversions, a return
rate paused and resumed at the same step, one and two catalysts,
incorrect totals, incomplete laps and an unsupported branching cycle.
Compare the native and serial restart at the intermediate state and
after the return. Check the matching trajectory, counts and RNG
through step ten. Repeat plane, serial and functional suites on PBS.
