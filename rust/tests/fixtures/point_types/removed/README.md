# First-step tail replacement

These files come from PBS 330385, DacAC-free-1, driver 44a24bc and
serial reference 316507. The unmodified stock `RESTARTS/restart1.dat`
and `RESTARTS/rng_state1` are named `first.stock` and `first.rng` here.
The B molecule disappears at iteration 1. C moves from slot 3 into
slot 0. The original R encounter still refers to 3, see #261.
Use `--serial-neighbors` with seed 1 and the supplied coordinates.
