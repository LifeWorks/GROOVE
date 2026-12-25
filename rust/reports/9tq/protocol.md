# Checkpoint continuity under startup instrumentation

For the distributed point pair and a multisite catalyst in a box or
a sphere, take the uninterrupted one-rank run to step eight as the
scientific reference. Start four ranks to step two, save immediately
after resharding onto two ranks, continue to step five with one rank
and finish on four. Use two workers for the middle launches. Keep
hierarchical rebalancing active. Repeat all segments with the startup
probe absent, passive and synchronized. Include empty ranks.

Require identical merged poses and species counts to the matching
uninterrupted interval, including both endpoints. Check all rank
outputs and native checkpoint files against the base setting, omitting
only timer columns and the startup probe itself. Check probe step,
mode, rank and synchronization, including the zero-length segment.
Check that no startup rows enter per-step exchange or traffic files.
