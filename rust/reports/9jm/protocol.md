# Independent checks of soluble join decisions

Replay both geometries using [9jl](../9jl/protocol.md) and the same
25 nm sphere and 42 nm cube. Use the creation-only schedule and
all three template indices. Retain the four original seeds, then
add 2 through 16 and 18. There are 24 original and 96 further
starts. Use reference 316507 for boxes and 311745 for spheres.

Compare each of 11 printed frames, all ten generator states,
bound pairs including rejection counters, all copy numbers and the
ordered association log. Accept a second final sample only after
checking its contents. Check each Rust center and site against the
wall independently. For each surviving link check its site distance
against 1 nm, allowing 0.000002 nm for coordinates printed to six
decimals. Record the first difference by field. Keep all divergences
and carry the two seed-17 sphere cases in the archive.

Run the historical seven-site fixture from tests/assembly.rs with
and without serial ordering. Keep the existing unshifted rejection
in the normal solver and compare the compatibility run to 311745.
Keep the last-step B state variation in the box separate from
these creation-only starts. Repeat the [RX1 handoff](../9jk/README.md)
using the [new pre-return controls](../9jl/box.tsv).
