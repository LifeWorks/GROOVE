# Reversible products on existing point species

[362593](362593.log.txt) and [362601](362601.log.txt) on `ce8ddd7a`
found [#440](https://github.com/LifeWorks/GROOVE/issues/440) in the
new test. The endpoints of a link carry the particle IDs in their
`particle` fields. Keep both [original receipts](receipts.tsv).

[362622](fixed/362622.log.txt) passed 954 tests and
[362628](fixed/362628.log.txt) passed 833 with the corrected
assertion on `c329a30b`. The tests add a competing product after a
rate edit, introduce an actual CD contact in both geometries and
insert two resident products between and after two template additions
with simultaneous creation and removal. The added species take IDs
5, 6, 9 and 10. A new binding product reserves no particle IDs.
The serial reader uses the added product count to identify a
shorter prefix even when both writers declare the same templates.

See [launches](fixed/queue.tsv) and [receipts](fixed/receipts.tsv).
