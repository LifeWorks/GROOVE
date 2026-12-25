# Changing explicit plane rates across restarts

`0e374b28` extends rate-only addition files to rod attachment (v9),
three types with an adapter (v16), and a plane with an irreversible
conversion (v19). The model retains the original geometry, templates,
state order and identities of reactions. A reversible rule takes both
rates. Only the conversion takes a single on-rate. A zero rate changes
future trials. Held bonds and converted sites survive the edit.

[Tests](../../tests/coupled/plane_rates.rs) cover active and retired
contacts. An encounter that needs a previous table after an edit
carries that writer through the second edit at the same step (v49).
The first ordinary step can then return to the original format.
Serial exchange across the edits requires the BR1 history.

* [346835](346835.log.txt) reached the held rod, but rejected the
  correct serial event counts. [#330](https://github.com/LifeWorks/GROOVE/issues/330)
  arose because the rod and a bulk model both have three reactions.
  `bd518658` selects the counters by the model, and still rejects a
  file with inconsistent totals.
* [346841](346841.log.txt), [346843](346843.log.txt) and
  [346844](346844.log.txt) passed 3 focused, 817 serial and 707
  functional checks. The suites overlap.

Follow the [protocol](protocol.md) and the [initial runs](../9ld/README.md)
through the [serial correction](../9le/README.md). The cross-language
tests include the pre-edit C++ state, returns after both edits and
another return after three more steps.
