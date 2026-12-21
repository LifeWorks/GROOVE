# Independent and release-coupled state changes on spatial owners

PBS 317310 used solver `bd752e3` and driver `51944c2`. For each of eight
inputs and three seeds, the [table](coupled.tsv) records eight MPI runs
including hybrid workers, a moving cut, continuation on a different grid
and a resume that requests no further steps. Over the 192 segments and
3,456 frames, every state, position and pairing matches the corresponding
single-rank history. Counts include the repeated segments.

- Python regenerates the channel 3 free draws by ID and channel 4 draws
  by ordered ID pair. It checks 712 free changes, 387 release-coupled
  changes and both pending and committed geometry. Of the attempted
  updates, 378 free switches and 651 releases reverted. None add edits.
- The reader reconstructs 1,151 associations and 1,104 releases. The
  state before the event determines the endpoint order. Copy numbers
  separate products by state, and the shared observable equals cumulative
  edits plus current dimers. With distinct names the two columns agree
  separately. The same comparison holds after changing rank counts.
- The checker decodes all v2 shards at the selected stops and compares
  local states, pairs, 463 history entries and total cumulative changes
  with the trajectory and observables.

317306 passed 610 serial checks, 317307 passed 13 partition checks with
93 MPI rows and 317308 passed 521 overlapping functional checks.
317312 at `0e4bf05` verified the archive against the original outputs.
See [commands](../../TESTING.md#owner-release-and-free-changes).
This comparison establishes repeatability across layouts for the spatial
solver. The serial random stream differs.
