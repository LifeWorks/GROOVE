# Live mixed ownership rounds

[347056](347056.log.txt) on `a6d5e603` uses a dedicated motion peer
for each Rust slab and the serializer from the original 8159fc9
classes. The [protocol](protocol.md) covers 24 motion steps on one
node. The Rust rank sends only its primary records to its C++ peer.
Each peer returns a complete updated set. The Rust ranks then exchange
whole groups by location and rebuild the one-cell neighborhood.
Every peer response, primary set and halo matched the geometric
reference after sorting by ID.

| Slabs and peers | Responses | Empty | Incoming complexes | Ghost complexes | Splits and joins |
|---|---:|---:|---:|---:|---:|
| 2 + 2 | 8 | 2 | 124 | 124 | 2 each |
| 3 + 3 | 24 | 12 | 248 | 248 | 4 each |
| 4 + 4 | 48 | 30 | 372 | 372 | 6 each |

The [owner table](owners.tsv) counts repeated arrivals over the full
outbound and return path. Each of the 12 splits has two monomer
owners in the [event table](events.tsv). The post-join records agree
exactly with the pre-split state. Recheck with
`python3 -B rust/reports/9lm/check.py | diff -u rust/reports/9lm/summary.tsv -`.

The same job passed seven data tests. The [24 old peer responses](../9co/peer.tsv),
[107 migration rows](../9bp/migration.tsv) and [40 event rows](../9bu/events.tsv)
match the earlier tables byte for byte. [347067 and 347069](ci/receipts.tsv)
pass 826 serial and 715 functional tests with overlapping coverage.
See [the rerun instructions](../../TESTING.md#live-legacy-slab-peers).
The paired protocol uses controlled translations. Original C++ solver
rank restarts and cross-language stochastic continuation remain open.
