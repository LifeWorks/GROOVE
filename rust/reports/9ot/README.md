# Free slab rotations with a single dimer

[348490](348490.log.txt) used solver `2f4567e4`, driver `9ef393c9`
and 8159fc9 Complex::propagate and GaussV. The [protocol](../9os/protocol.md)
freezes both populations and the three slab layouts. All 1,890
comparisons of [primaries, halos and streams](motion.tsv) agreed,
including fresh processes after steps six and seven. [check.py](check.py)
also checks the [axis](axes.tsv) of the dimer in every path. All 48
advances changed its direction. The 210 repeated vectors matched
exactly. Maximum length drift was below 9e-13 nm.

Only the dimer remained. It changed owners twice per layout.
The other slabs stayed idle for 16, 32 and 48 slab steps respectively.
Their generator state stayed constant. See also the [62-group
control](../9os/README.md).

[Summary](summary.tsv) counts migrations only on the Rust paths.
The original [prescribed routing](paired.tsv), split and join events
and the separate [legacy peer](peer.tsv) controls match 9oj. This
comparison covers pose updates on complete groups and fixed grids.
The rank-file clock has a [separate control](../9ou/protocol.md).
