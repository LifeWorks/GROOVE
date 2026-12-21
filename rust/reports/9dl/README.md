# Spatial owner output

PBS 317273 on capybara ran solver `84bbb84` with driver `f9a80a2`.
[Output hashes](output.tsv) cover 60 MPI and hybrid segments. [Joined
table hashes](joined.tsv) cover 26 calls across a four-rank MPI to
two-rank hybrid restart. [Commands](../../TESTING.md#spatial-owner-output)
include the separate archive check.

The input has eight point particles. Two seeds exercise free motion,
three competing rules without labels, one shared label, three labels,
and two labels with a shared homodimer column. The driver reconstructs
each rank's species counts, histogram, labels and both atoms per particle
from the owner trajectory. It checks the event totals and reciprocal
links, merges with the public readers, rereads combined CIFs, and checks
each frame against a single-rank run. Empty rank frames retain their
headers. No rank reads the global trajectory while solving.

- 1,660 trajectory frames, 414 tables, 980 CIF frames including 207 empty.
- 304 matching files with rank output enabled and disabled, covering
  events, particle rows, automatic observations, manifests and shards.
- At step 7 the joined files include one extra sample between scheduled
  steps 6 and 9. Shared labels include time zero. Multiple distinct
  labels follow the serial convention and omit time zero.
- 317269 passed 603 serial checks. 317270 passed 514 overlapping functional
  checks. 317271 reproduced the 16 rows from 317259. 317275 at `a66f99e`
  verified the archived tables, original rank files and comparison pairs.

These checks cover fixed point populations in a box. Per-change logs
are tracked separately in [#150](https://github.com/LifeWorks/GROOVE/issues/150).
