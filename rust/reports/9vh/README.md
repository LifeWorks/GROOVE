# Native and serial point additions after placing both partners

On `c329a30b`, driver `437e7c0a` used [316507](queue.tsv) for the
box and the 311745 sphere reference. Read the [protocol](protocol.md)
before comparing the two outcomes.

| Job | Case | Continued | Refused before activation |
|---|---|---:|---:|
| 362756 | [Fixed box](fixed_box.tsv) | 12 | 4 |
| 362765 | [Changing box](dynamic_box.tsv) | 16 | 0 |
| 362772 | [Fixed sphere](fixed_sphere.tsv) | 16 | 0 |
| 362774 | [Changing sphere](dynamic_sphere.tsv) | 16 | 0 |

The four refusals share the same seed 7 placement in the fixed box.
The minimum CD distance is 1.701082609 nm with a 2 nm capture radius.
All three paths rejected the overlap. In all 60 continuations the
native split matched exactly and the two directions of C++ exchange
matched the counts, final coordinates and MT states. See the
[receipts](receipts.tsv).
