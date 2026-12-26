# W09 · Independent surface channels

PBS [369756](369756.log.txt) at `1fb85158` used the same solver as the R11c module gate. The [driver](../../pbs/network_scope.py) removes unrelated species or reactions from existing fixtures. The rates and selected original coordinates are retained. [Counts](scope.tsv) and [raw stock files](reference.zip) include the C++ outcomes, all serial cuts and the initial Rust rejections.

- #509. With nine scaffold reactions removed, U converts to P at the first step. The inactive scaffold remains to preserve the starting rotations. Removing the scaffold itself in the plane fixture leaves the independent adapter and enzyme contacts. The U site binds the adapter in step one. Rust rejected the first as incomplete and the second for its stateful plane.
- #510. Remove B and its reactions from fast-memcycle. One explicit rod and a lipid alternate capture and release while A(a) stays free. Rust required a second rod and an unrelated soluble pair.

All three original processes exited zero. Each Rust input failed at loading. Require matching site counts, original observables where declared, XYZ, active generator states, both directions of serial interchange and a native continuation. Use `SURFACE_SET=network` with `surface_replay.pbs`.
