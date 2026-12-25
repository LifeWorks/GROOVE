# Association across a face followed by migration of the bound point

Repeat 9nv at x offset −0.2 nm for both declaration orders. The earlier
−0.6 case had x = −0.555 and −0.257 at steps two and three. This new
placement should straddle the face while the complex moves. In addition
to all ten original comparisons, advance directly through step three on
one and four ranks without intervening repartitioning. Check for a
cross-face association at two, migration of the connected pair at three
and a release at four after transferring the step-three save to two
ranks with two workers each. Require identical merged results including
the independent continuation with the U edit at two. Keep endpoint
identity, origin and destination ranks and per-step migration counts.
All exposures here are directed tests on a previously observed seed.
Use ANCHOR_MIGRATION=1 with the 9nv settings.
