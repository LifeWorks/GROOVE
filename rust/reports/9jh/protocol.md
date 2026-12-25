# Stateless two-site rigid source and removal

Keep the failure at cef17ef and the corrected runs at c3f5e93 for
[#289](https://github.com/LifeWorks/GROOVE/issues/289). Use the
homoTrimer A template with c and q, initial coordinates from the
cycle input, and no state declarations. Cover both site orders in
the population pattern. For each order use seeds 1, 17, 123 and
832, with a shared edit and binding counter on 17 and 832.
Use a source rate of 0.2 and removal rates 2e5 and 1e6. Each shape
has 8 source, 16 sink and 16 combined starts.

Check c and q copy conservation, live and issued IDs, cumulative
edits and final counters. At steps 2 and 3 compare the native
continuation and reimport the RX1 export with its stream. Compare
fresh counts, final coordinates, MT state and both restart directions
to the original 316507 and separately to diagnostic 317429.
For a sphere use 311745 for births alone. As in [9iy](../9iy/README.md)
keep removals on Rust for this geometry (#232). Retain unsupported
C++ imports, mismatches and missing controls explicitly.

Use [9iw](../9iw/protocol.md) with the same two-site template for
empty, birth and replacement in both shapes. Verify the edit
decisions, component owners, checkpoints, output, counters and
rank-changing restarts for all six layouts. Preserve the original
3 through 7 site differential and distributed controls.
