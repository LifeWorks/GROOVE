# Independent transfers and same-side partners

At `bb125b67` the [six-template model](../../tests/fixtures/compartment/partners/model.inp)
lists I, B, C, O, D and A in that order. Slots can change only between
A and B or between C and D. I and O stay on their own side. Use the
template side when checking initial placement, join motion, reflection,
release of a group and the restored population. Select the transfer
site, relative diffusion, distance cutoff and two rates per pair.

[346871](346871.log.txt) passed the crossing and binding cases.
One rejection control changed mobility as well as the transfer.
At `cfed84c2` [346873](346873.log.txt) separated these conditions
and passed nine integration and two component checks
([#336](https://github.com/LifeWorks/GROOVE/issues/336)).
All four transferable slots crossed during the six seeds. After
transmission was disabled the labels stayed unchanged. Reopening the
two channels at the same instant reproduced the uninterrupted path.
Another test held the two same-side dimers, restored their checkpoint
and released both after an edit. See [the tests](../../tests/coupled/transit.rs).

Keep the [#335](https://github.com/LifeWorks/GROOVE/issues/335)
fresh C++ limitation separate from the TX1 comparisons.
