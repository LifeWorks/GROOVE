# Automatic seeds and initialization

[Issue 700](https://github.com/LifeWorks/GROOVE/issues/700) · [First installation](../jobs/378791.log.txt) · [Targeted recheck](../jobs/378794.log.txt) · [Archive digests](SHA256SUMS)

The [first receipt](378791-1.json) and [solver log](378791-1.txt) show
a rejected initialization for seed 1802606142. The
[second replica](378791-2.json) succeeded with 3863183124.
The [original screen](interrupted.png) correctly showed failure for
this mixed batch. `Particle::place` samples orientations at startup.
`translate_centers` relocates centers. In `Simulation::separate_sites`
a reactive pair inside its reaction radius with both positions fixed
must be rejected. A center file cannot fix all initial site positions.

PBS 378794 exercised the same desktop archive built by 378791.
[Released 0.6.0](reject-0.6.0.log.txt) and
[the development build](reject-0.7.0.log.txt) rejected the same
seed and centers with exit 1. Keep both checks. The supplied-center
experiment continues to require exact checkpoints and tables for 123
and 124, including replay and restart. The [automatic run](automatic.png)
uses the same checked seven-iteration model and solver-selected placement.
Both [3640226724](378794-1.json) and [545336447](378794-2.json)
reproduced the direct CLI checkpoint, counts, transition table, histogram
and observables byte for byte. No seed was retried. Neither input
reference nor solver changed.

This job also rechecked the released checkpoint, three exact joined
series and both installation command blocks on a virtual X11 display.
The archive hashes above identify a rehearsal. Release files are
tracked separately in the [checklist](../../../NATIVE_STUDIO_RELEASE_CHECKLIST.md).
