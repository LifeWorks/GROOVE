# Original reader on resident contact declarations

Use both geometries, two orders, two arrow forms and four seeds
from [9vq](../9vq/protocol.md). Use the default serial executable
from stock job 317103, the comparison neighbor order in Rust and
the checkpoint frame reader from 9ue. No further edits occur once
a particular comparison starts.

For each input, write serial checkpoints on the initial parent,
after the first and second catalyst activation (all at step zero),
at four before and after suspending both new forward channels, at
six after enabling them and at eight. At each cut, restore with the
Rust reader from both formats. Compare every later frame of either
reader with the Rust native continuation. Compare the original C++
reader of each Rust checkpoint to the same path independently.
Require identical site states and links, labels, association totals
and MT generator state. Coordinates may differ by at most 1e-10 nm.
Preserve all stock differences including the previously observed
reversible-contact exceptions. Check the seven-particle population
and compare at full checkpoint precision, not via rounded XYZ text.
