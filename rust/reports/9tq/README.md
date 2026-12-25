# Measurements after changing checkpoint owners

[358882](358882.log.txt) tested `7bd4f5ba` with driver `5e0f42f5`.
All [36 segments](cuts.tsv) matched the one-rank references for the
point pair and the rigid shared catalyst in a box and a sphere.
The 4 → 2 → 1 → 4 sequence includes a save with zero solver steps
on two ranks and two workers per rank. All three modes agreed on
108 frames, 324 particle rows and the serialized outputs. Across
99 rank starts, 36 had no local particles. The per-step files contain
exactly 207 rank steps. Initial measurements are separate, including
step 2 after the pause and step 5 after the next change of grid.
See the [protocol](protocol.md) and [invocations](queue.tsv).
