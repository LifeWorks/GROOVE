# 9fm · Two point additions and rate edits in a sphere

`d849d1b034cc2ccc4848e44c104b647daf1afba4` extends I05 to spherical
point restarts. New types obey the parent diameter limit. Native and
distributed readers retain the parent particles and place additions
inside the sphere. Each distributed point's keyed stream continues
through both radial rejections and contact retries. 317959 and 317960
passed 698 and 604 overlapping checks.

## Serial exchange

`00a83c01e0a96d08c0458f0aa78510a39983dba4` tested both edit orders on
four seeds. Rust places all 24 new points in two batches of 12. Each
case also edits the old and new pair rates. The spherical serial
reference is the adjusted 311745 build used by [the earlier sphere
tests](../../TESTING.md#soluble-point-pairs-in-a-sphere), with SHA-256
`c089ecc250bc2f00c0351c821a3812022d115031e61c8ee542798af1347faa1b`.

| Job | Radius | Add step | Return step | Outcome at or before step 10 |
| --- | ---: | ---: | ---: | --- |
| [317965](point_add.tsv) | 16 nm | 1 | 3 | Peak added dimer counts from 3 to 8 |
| [317966](dynamic_add.tsv) | 806 nm | 3 | 5 | 10 births from free parents or 9 from bound parents |

All 32 cases matched after native splits and four separate edit
checkpoints. For imports from the C++ parent and returns to C++,
the aligned count suffixes, final XYZ and 448 generator states
agreed. The comparison uses the 4,996 active bytes and permits the
serial writer's final duplicate count row.

The first collector at 2cc314a failed 317967. [#211](https://github.com/LifeWorks/GROOVE/issues/211)
identified a comparison of MT19937 words without the draw index.
The first case's parent and edits have indices 30, 30, 191, 401 and 401
within one block. 317968 at 8277527 rechecked both parts. The [128
prefixes](prefixes.tsv) retain all old particle rows and consume draws
only during additions.

## Distributed comparison

`5c6cabb4521d6b6b270acf0ae75b1ab9990d6901` ran [317963](additions.tsv)
in a 6 nm sphere. It independently replays first draws and retries
for each new ID, including two kinds of state change, disabled
channels and ongoing births and removals. Across 288 segments and
1,392 frames, 2,480 appended points required 767 collision retries.
Rejection at the wall consumed 2,070 additional proposals during
initial placement and 656 during retries. The 3,184 shards include
88,655 histories with 88,165 referring to new IDs. 317964 produced
the [9ea box table](../9ea/additions.tsv) byte for byte.

317969 at `baf8a2515a36115aaa469d30a4cac40a9b372b4b` checked both
raw runs and the serial files. See [commands](../../TESTING.md#spherical-point-additions).
