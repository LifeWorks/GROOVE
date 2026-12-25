# Inspect the very first added point clocks

Repeat the [9tl protocol](../9tl/protocol.md) on the original solver.
Use a separate zero-duration two-rank hybrid addition and resume
the resulting manifest in the pause arm. Set restartWrite to one
and require all new steps to publish their clocks. Check the initial
frame of every segment even if no new manifest was scheduled (#431).
