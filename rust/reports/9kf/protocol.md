# Adding species and population reactions to fixed rigid systems

Start with a box or sphere containing a three-type rigid system with
a bound pair. Keep a second case with no bond. Disable transition
tables. Apply a rate edit, add two more multi-site templates, and
include births and losses with the last addition. Check both the
newly introduced bodies and the free members of old types. Bound
members must stay out of the initial removal pools. The first step
after addition must see the new rules. An immediate resave must
retain the particle and encounter histories without applying a
population draw.

Use two sources of different types with stateful products, plus
two or more independent selective or unconditional removals.
Repeat with the original binding products and with a later rate
file that suspends births or disables losses. Compare direct and
staged native restores at every file prefix against RX1 imports.
Continue from each physical stage, comparing counts, observations,
ID order, generator states and final frames. Keep unsupported
transition tables and duplicate sources or losses as negative tests.
Retain the existing additions to fixed populations and verify the
corresponding additions across rank layouts on PBS.
