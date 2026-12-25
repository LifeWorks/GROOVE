# Serial absolute IDs in point worker outputs

The first attempt 361694 stopped before the first row. A population
header `4 0` was interpreted as the type of the following reaction.
Keep the [log](361694.log.txt), [partial archive](initial.zip)
and [#437](https://github.com/LifeWorks/GROOVE/issues/437).
After pairing the ID and type lines, 361721 on `c1c80db1` checked
1,968 rows. See the [protocol](protocol.md), [launch](fixed/queue.tsv),
[receipt](fixed/receipts.tsv), [changes](changes.tsv) and [archive](proof.zip).

[9ra](../9ra/README.md) numbered both bindings before population
reactions after a rate edit. [9ta](../9ta/README.md) preserves
the original AR binding at absolute numbers 0 and 1 and the source
at 2. The optional removal follows at 3. The appended CD binding
then starts at 3 or 4. This follows [#412](https://github.com/LifeWorks/GROOVE/issues/412).
The checker derives the expected numbering from the original input
and the added reaction in each directory.

The [sphere](sphere.tsv) group changed 32 directory digests.
[Box population](population_box.tsv) and [sphere population](population_sphere.tsv)
changed 48 each. In these directories 256 serial snapshots changed
only in the absolute IDs. The other 1,856 files, including every
native checkpoint and saved generator, agree exactly. See the
[Git replay](../9ut/README.md) before reusing these three tables.
