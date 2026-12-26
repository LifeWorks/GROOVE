# Resident conditional selection, edits and restart

[PBS 367681](367681.log.txt) on [a18fdbc5](queue.tsv) passed all
35 [rigid tests](../../tests/rigid_rates.rs). See [the parser](../../src/input.rs),
[ordered compilation](../../src/site_rules.rs) and the
[history update](../../src/checkpoint.rs). Both failures before this
result remain at [9xp](../9xp/README.md) and [9xq](../9xq/README.md).

The [original trace](../9xr/README.md) gives the A-B bond expected in
the trimer. Native and serial-format paths agree with the initial
declaration, immediate reload and a stop and restoration. The same
rate row also works when the file introduces an extra template.
The independent two-body control uses the existing seed-17 contact
with the fallback rate set to zero. The added guard binds at the first
step, disabling it keeps the particles free, and restoring it reproduces
the active counts, labels, XYZ and generator. The checks still reject
reversed duplicate conditions, a pair without geometry and an
inconsistent release rate.
