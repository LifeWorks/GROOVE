# 9fl · Population changes in reflecting spheres

Both runs used `337ee2f1993b1ace149b459854ce648d684bb18a`. Counts
include repeated segments on different layouts. See the [rerun
commands](../../TESTING.md#distributed-spherical-points) and
[checks against raw results](check.py).

| PBS | Radius | Segments | Frames | Shards |
| --- | ---: | ---: | ---: | ---: |
| [317949](population.tsv) | 10 nm | 210 | 3,906 | 1,407 |
| [317950](birth.tsv) | 20 nm | 198 | 3,510 | 1,332 |

317949 checks 12,694 independent births, 5,100 births from parents,
17,530 removals and 2,172 state changes. The reference tracks each
new ID's stream through 11,688 rejected source positions and 2,584
retries for offspring. It reconstructed 41,837 positions with maximum
error 1.47e−14 nm. The v4 checkpoint sample includes 414 empty shards
and 762 negative local counter entries. Communication accounting covers
52,350 routes and 39,711 messages.

317950 adds reactive parents. Free parents produced 4,167 new points,
bound parents 4,761. There were 5,684 removals, 3,143 rejected wall
placements and 2,655 collision retries, including 129 concurrent
conflicts. Of 2,727 captures and 2,099 releases, 357 events fell
between sampled frames. Among 13,493 saved encounter histories, 13,055
involved offspring, including 5,467 across domains.

317954 on `cd99f4f4aa156a82f47f77c9b2a1b3c05e983060`
verified all 408 runs and 2,739 shards against the archived tables.
