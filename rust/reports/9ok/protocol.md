# A single diffusing dimer and idle motion peers

Apply the 9oj protocol to only the original group zero (IDs 0 and 203),
with SLAB_PAIR_ONLY=1. This keeps every seed, plane, pose and grid
choice for that group. Every step has exactly one owner. Test all other
owners including those with only a ghost and those without any record.
Require no generator change on any idle slab, including a slab after it
relinquishes its primary. Check each subsequent pose, halo, membership
and rank stream on the two fresh-process continuations against all-Rust
records. Count migrations from the single Rust path on each grid.
