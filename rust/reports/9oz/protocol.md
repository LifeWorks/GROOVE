# Distributed initialization at a serial point checkpoint

Preserve the serial absolute step, poses, states, IDs and observable
counts. Start independent streams with a required explicit seed.
Only the root supplies the serial snapshot or original text input.
All layouts must agree on that seed, grid and model before scatter.
Keep ordinary distributed manifest restarts unchanged.

Use a stateful test with signed observables and both rate directions.
Check 1, 2 and 4 ranks and manifest recovery after two advances. A
different seed must leave the origin unchanged and alter the next
step. Reject multiple sources and unsupported input combinations.
Run serial and release tests on PBS, then check the 9ou cut files
with real MPI across layouts.
