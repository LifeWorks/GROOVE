# Tracked RX1 append order

Apply the [9jw](../9jw/README.md) result to the serial RX1 handoff.
A tagged soluble rigid step retains the retirement list for remapping
and appends its new members before the next spatial and state updates.
Independent point replacement still reuses the original slots. A
fresh C++ run or a restart without the optional tag keeps its original
algorithm.

Repeat the three 9jw builds without the isolated change. Compare the
12 summary and cut tables byte for byte with 9jw, including the two
diagnostic builds per pair of schedules and all 672 returns. Reproduce
the frame decisions, structures and state tables from the directed
build. Retain all header, count, RNG and coordinate changes relative
to 9jv. Check the 40 two-site stateless starts and their 80 cuts.
Use the current Rust solver, the tracked C++ sources and the same
historical comparison models. Keep #7, #105, #106, #164 and #232 in
the compatibility record.
