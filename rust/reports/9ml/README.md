# Declaring the plane site first

[347461 through 347464](receipts.tsv) used solver `8cae5526` and
driver `2db3d9c4`. The [four schedules](summary.tsv) retain the
[9mi](../9mi/README.md) counts, labels, coordinate histories, final
positions, random states and initial coordinates exactly. All 1,152
native and 1,152 serial continuations and 576 returns to the original
program matched. See the [comparison](check.py) and [protocol](protocol.md).

Two original-input outcomes must stay separate. In the mixed order
the 24 syn-first contest and adapter cases per rate schedule supply
a complete original run. Rust initially rejected all 48 imports at
reaction record 397 ([#358](https://github.com/LifeWorks/GROOVE/issues/358)).
The original program orders the catalyst first in the two species
lists and detailed reactants. Its detailed products follow the
declaration. See the [replay](../9mm/protocol.md).

The other 240 original starts returned -6 in this experiment
([#357](https://github.com/LifeWorks/GROOVE/issues/357)). Count them
as unavailable. Preserve the C++ return checks separately from these
missing inputs. The PBS jobs completed the comparison and retain each
result in its own row.
