# Verify histories in the two common-revision addition controls

The first two 9qa additions tables changed in history and new_peer
for 36 box rows and 35 sphere rows. Before interpreting this as #396,
look at all 144 dynamic trajectories in 9pa and 9qa. Decode every
owner shard. Require unchanged IDs, bindings, coordinates, components,
active models, batch starts and histories at every unaffected key.
Derive the exact set to remove using only the old partner map. The
lower endpoint must remain unbound and the upper peer must already
be in a bound pair on the same step. Reconstruct history and new_peer
for every row in both revisions. Require all other table fields and
all rows outside the dynamic cases to agree, including the four output
digests. Retain all individual removed entries and per-step summaries.
